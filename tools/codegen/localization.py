"""Resolve catalog labels and render sparse runtime tables for the supported locales."""

from collections import defaultdict
from gettext import GNUTranslations
from zipfile import ZipFile
import re
import xml.etree.ElementTree as ET

from .catalog import read_json
from .language_groups import source_rows
from .output import GENERATED
from .policy import locale_parents
from .relations import variant_name
from .rust import literal


METADATA_FEATURES = {
    'bban-character-kind': '13616',
    'label-source': None,
    'language-status': 'language-relations',
    'mic-kind': '10383',
    'mic-status': '10383',
    'numbering-system-kind': 'numbering-systems',
    'paper-size': 'regional-preferences',
    'region-level': 'regions',
    'subdivision-kind': '3166-2',
    'unit-category': 'units',
}
CODE_LABELS = {'216', 'calling-codes'}

# Handwritten enum variants whose spelling is unrelated to the display label.
METADATA_VARIANTS = {
    'label-source': {'ICU4X': 'Icu4x', 'CLDR': 'Cldr', 'UNECE': 'Unece'},
    'paper-size': {'US-Letter': 'UsLetter'},
}


def package_labels(path):
    """Read packaging code and label pairs from the annex to Decision 2013/524/EU."""
    return package_labels_xml(path.read_text(encoding='utf-8'))


def package_labels_xml(xml):
    source = xml.replace('&nbsp;', '\u00a0').replace('&thinsp;', '\u2009')
    labels = {}
    for row in ET.fromstring(source).findall('.//{*}tr'):
        cells = [' '.join(''.join(cell.itertext()).split()) for cell in row.findall('./{*}td')]
        if len(cells) != 2 or not re.fullmatch('[A-Z0-9]{2}', cells[1]):
            continue
        label, code = cells
        if code in labels and labels[code] != label:
            raise ValueError(f'ambiguous packaging label in EU annex: {code}')
        labels[code] = label
    return labels


def package_spelling(label):
    # The current English workbook sometimes uses `cms *` for `cm ×`.
    return re.sub('[^a-z0-9]+', '', re.sub(r'cms\b', 'cm', label.lower()).replace('×', 'x').replace('*', 'x'))


ICU_CATALOGS = (
    '639-1', '639-2', '639-3', '3166-1', '15924', '4217',
    '8601-month', '8601-weekday', 'regions', 'time-zones',
)


def targets(data):
    result = read_json(data / 'localization/targets.json')
    if 'en-US' not in result or len(result) > 256:
        raise ValueError('catalog localization targets require en-US and at most 256 locales')
    return dict(sorted(result.items()))


def locale_chain(locale, parents):
    """Walk CLDR parentLocale overrides before dropping a regional or script subtag."""
    visited = set()
    while locale != 'root':
        if locale in visited:
            raise ValueError(f'cyclic CLDR locale inheritance: {locale}')
        visited.add(locale)
        yield locale
        locale = parents.get(locale, locale.rsplit('_', 1)[0] if '_' in locale else 'root')


def cldr_locale(tag, options):
    return options.get('cldr', tag.replace('-', '_'))


def archive_xml(archive, directory, locale):
    try:
        return ET.fromstring(archive.read(f'common/{directory}/{locale}.xml'))
    except KeyError:
        return None


def cldr_labels(main, subdivisions, chain):
    labels = {'3166-2': {}, 'numbering-systems': {}, 'units': {}}
    unit_fields = defaultdict(dict)
    for locale in reversed(chain):
        source = archive_xml(subdivisions, 'subdivisions', locale)
        if source is not None:
            for row in source.findall('.//subdivision'):
                if not row.get('alt') and row.text not in (None, '↑↑↑'):
                    labels['3166-2'][row.get('type')] = row.text
        source = archive_xml(main, 'main', locale)
        if source is None:
            continue
        for row in source.findall('.//types/type[@key="numbers"]'):
            if not row.get('alt') and not row.get('scope') and row.text not in (None, '↑↑↑'):
                labels['numbering-systems'][row.get('type')] = row.text
        for unit in source.findall('.//unitLength[@type="long"]/unit'):
            fields = unit_fields[unit.get('type')]
            for field, path in [('name', 'displayName'), ('other', 'unitPattern[@count="other"]')]:
                node = unit.find(path)
                if node is not None and not node.get('alt') and node.text not in (None, '↑↑↑'):
                    fields[field] = node.text
    for code, fields in unit_fields.items():
        name = fields.get('name')
        pattern = fields.get('other', '')
        # A simple count prefix leaves a standalone unit name.
        if name is None and pattern.startswith('{0}'):
            name = pattern.removeprefix('{0}').strip()
        if name:
            labels['units'][code] = name
    return labels


def gettext_locales(tag, options):
    """Try the exact gettext locale before its language, respecting Chinese scripts."""
    candidates = [tag.replace('-', '_'), cldr_locale(tag, options)]
    language = tag.split('-', 1)[0]
    if language != 'zh':
        candidates.append(language)
    if tag == 'no-NO':
        candidates.insert(0, 'nb_NO')
        candidates.append('nb')
    return tuple(dict.fromkeys(candidates))


def gettext_labels(archive, locales, standard, names):
    catalogues = []
    for locale in locales:
        try:
            with archive.open(f'iso_{standard}/{locale}.mo') as file:
                catalogues.append(GNUTranslations(file))
        except KeyError:
            continue
    result = {}
    for code, english in names.items():
        # GNU gettext returns the original msgid both for a miss and an identical label.
        # Only a different label adds coverage beyond the canonical English fallback.
        for catalogue in catalogues:
            label = catalogue.gettext(english)
            if label != english:
                result[code] = label
                break
    return result


def validate_inputs(data, provenance, current):
    files = provenance['files']
    for name in ('numbering-locales.zip', 'catalog-subdivisions.zip'):
        if files[name]['release'] != current['release']:
            raise ValueError(f'{name} must match the pinned CLDR release')
    revision = read_json(data / 'iso/provenance.json')['revision']
    for name in ('catalog-gettext.zip', 'iso_639-5.json'):
        if files[name].get('revision') != revision:
            raise ValueError(f'{name} must match the pinned iso-codes revision')


def build(data, catalogs, localized, configured):
    by_id = {catalog.spec.standard: catalog for catalog in catalogs}
    registry = data / 'registries'
    eu_english = package_labels(registry / 'oj-2013-524-en.xhtml')
    package_codes = {
        row.code for row in by_id['packaging'].entries
        if package_spelling(eu_english.get(row.code, '')) == package_spelling(row.name)
    }
    iso_names = {
        row['code']: row['name']
        for row in read_json(data / 'iso/iso_3166-2.json')['3166-2']
        if 'code' in row
    }
    group_names = {
        row['alpha_3']: row['name']
        for row in read_json(registry / 'iso_639-5.json')['639-5']
    }
    loc_groups = {code: (english, french) for code, english, french, *_ in source_rows(data)}
    # The Library of Congress owns the group meanings and hierarchy.
    group_names = {
        code: english for code, english in group_names.items()
        if code in loc_groups and english == loc_groups[code][0]
    }
    crosswalk = read_json(registry / 'unit-crosswalk.json')['unece_to_cldr']
    parents = locale_parents(data)
    translations = {}
    coverage = {}
    with (ZipFile(registry / 'numbering-locales.zip') as main,
          ZipFile(registry / 'catalog-subdivisions.zip') as subdivisions,
          ZipFile(registry / 'catalog-gettext.zip') as gettext,
          ZipFile(registry / 'catalog-packaging.zip') as packaging):
        for tag, options in configured.items():
            if tag == 'en-US':
                coverage[tag] = {
                    id: {'english': len(catalog.entries)}
                    for id, catalog in sorted(by_id.items())
                }
                continue
            chain = tuple(locale_chain(cldr_locale(tag, options), parents))
            cldr = cldr_labels(main, subdivisions, chain)
            candidates = gettext_locales(tag, options)
            sources = {
                id: {code: (label, 'icu4x') for code, label in rows.items() if label}
                for id, rows in localized[tag].items()
            }
            sources['3166-2'] = {
                code: (label, 'iso-codes')
                for code, label in gettext_labels(gettext, candidates, '3166-2', iso_names).items()
            }
            sources['3166-2'].update({
                entry.code: (label, 'cldr')
                for entry in by_id['3166-2'].entries
                if (label := cldr['3166-2'].get(entry.code.lower().replace('-', '')))
            })
            sources['639-5'] = {
                code: (label, 'iso-codes')
                for code, label in gettext_labels(gettext, candidates, '639-5', group_names).items()
            }
            if tag == 'fr-FR':
                sources['639-5'].update({
                    code: (french, 'library-of-congress')
                    for code, (_, french) in loc_groups.items() if french
                })
            sources['numbering-systems'] = {
                code: (label, 'cldr') for code, label in cldr['numbering-systems'].items()
            }
            sources['units'] = {
                row.code: (label, 'cldr') for row in by_id['units'].entries
                if (label := cldr['units'].get(f'{row.metadata["category"]}-{row.code}'))
            }
            annex = f'oj-2013-524-{tag.split("-", 1)[0]}.xhtml'
            if annex in packaging.NameToInfo:
                package_names = package_labels_xml(packaging.read(annex).decode('utf-8'))
            elif tag == 'fr-FR':
                package_names = package_labels(registry / annex)
            else:
                package_names = {}
            sources['packaging'] = {
                code: (label, 'eu-annex')
                for code, label in package_names.items()
                if code in package_codes
            }

            # Retain translations already shipped with the French catalog.
            package = read_json(data / 'localization/fr-FR.json') if tag == 'fr-FR' else {}
            metadata = {}
            for id, labels in package.items():
                if id in METADATA_FEATURES:
                    metadata[id] = labels
                else:
                    codes = {row.code for row in by_id[id].entries}
                    for code, label in labels.items():
                        if code not in codes:
                            raise ValueError(f'unknown package label: {tag}/{id}/{code}')
                        sources.setdefault(id, {}).setdefault(code, (label, 'package'))

            trade = sources.setdefault('trade-units', {})
            for row in by_id['trade-units'].entries:
                if 'packaging_code' in row.metadata:
                    label = sources['packaging'].get(row.metadata['packaging_code'])
                else:
                    label = sources['units'].get(crosswalk.get(row.code))
                if label:
                    trade[row.code] = label
            results = {}
            counts = {}
            for id, catalog in by_id.items():
                rows = sources.get(id, {})
                labels = {}
                origins = defaultdict(int)
                for entry in catalog.entries:
                    if id in CODE_LABELS:
                        origins['code'] += 1
                        continue
                    value = rows.get(entry.code)
                    if value is None:
                        origins['english-fallback'] += 1
                        continue
                    label, origin = value
                    label = re.sub(r'[\t\r\n]+', ' ', label).strip()
                    if not label:
                        raise ValueError(f'invalid localized label: {tag}/{id}/{entry.code}')
                    origins[origin] += 1
                    if label != entry.name:
                        labels[entry.message_id] = label
                results[id] = (catalog.spec.feature, labels)
                counts[id] = dict(sorted(origins.items()))
            for id, labels in metadata.items():
                variants = METADATA_VARIANTS.get(id, {})
                results[id] = (METADATA_FEATURES[id], {
                    f'iso-meta-{id}-{variants.get(code, variant_name(code))}': label
                    for code, label in labels.items() if code != label
                })
            translations[tag] = results
            coverage[tag] = dict(sorted(counts.items()))
    return translations, coverage


def locale_aliases(configured):
    aliases = {}
    counts = defaultdict(int)
    for tag in configured:
        counts[tag.split('-', 1)[0]] += 1
    for index, (tag, options) in enumerate(configured.items()):
        language = tag.split('-', 1)[0]
        names = [tag, *options.get('aliases', [])]
        if counts[language] == 1:
            names.append(language)
        for name in names:
            if name in aliases:
                raise ValueError(f'duplicate catalog locale: {name}')
            aliases[name] = index
    return aliases


def render_tables(configured, translations):
    aliases = locale_aliases(configured)
    groups = defaultdict(lambda: defaultdict(dict))
    for tag, catalogs in translations.items():
        index = aliases[tag]
        seen = set()
        for _, (feature, labels) in catalogs.items():
            for id, label in labels.items():
                if id in seen:
                    raise ValueError(f'duplicate localized message: {tag}/{id}')
                seen.add(id)
                groups[feature or 'metadata'][id][index] = label

    out = [GENERATED, '''
use super::CatalogLabels;

pub(super) fn locale_index(tag: &str) -> Option<u8> {
    match tag {
''']
    for tag, index in sorted(aliases.items()):
        if index != aliases['en-US']:
            out.append(f'        {literal(tag)} => Some({index}),\n')
    out.append('        _ => None,\n    }\n}\n\npub(super) const LABELS: &[CatalogLabels] = &[\n')
    resources = {}
    for feature, names in sorted(groups.items()):
        if feature != 'metadata':
            out.append(f'    #[cfg(feature = {literal(feature)})]\n')
        rows = bytearray()
        offsets = []
        for id, labels in sorted(names.items()):
            values = [labels.get(index, '') for index in range(max(labels) + 1)]
            if any(any(char in value for char in '\t\r\n') for value in values):
                raise ValueError(f'invalid catalog table field: {id}')
            offsets.append(len(rows))
            rows.extend(('\t'.join([id, *values]) + '\n').encode('utf-8'))
        name = f'{feature}.tsv'
        resources[name] = bytes(rows)
        out.append(f'    CatalogLabels {{\n        rows: include_str!("labels/{name}"),\n')
        out.append(f'        offsets: &{offsets},\n    }},\n')
    out.append('];\n')
    return ''.join(out), resources
