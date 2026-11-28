"""Select fr-FR labels for the maintained catalog and metadata enums."""

import re
import xml.etree.ElementTree as ET

from .catalog import read_json
from .language_groups import source_rows
from .output import GENERATED
from .relations import variant_name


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
# These catalogs carry proper names or trade terminology that are kept in the
# authoritative label when there is no equivalent in the French sources.
PARTIAL = {'3166-2', 'trade-units'}
CODE_LABELS = {'216', 'calling-codes'}

# Handwritten enum variants whose spelling is unrelated to the display label.
METADATA_VARIANTS = {
    'label-source': {'ICU4X': 'Icu4x', 'CLDR': 'Cldr', 'UNECE': 'Unece'},
    'paper-size': {'US-Letter': 'UsLetter'},
}


def package_labels(path):
    """Read packaging code and label pairs from the annex to Decision 2013/524/EU."""
    source = path.read_text(encoding='utf-8').replace('&nbsp;', '\u00a0').replace('&thinsp;', '\u2009')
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


def unit_label(unit):
    name = unit.findtext('displayName')
    if name not in (None, '↑↑↑'):
        return name
    pattern = unit.findtext('unitPattern[@count="other"]', default='')
    # Where CLDR has no standalone display name, its simple plural pattern
    # supplies the unit's name when the number precedes the entire name.
    return pattern.removeprefix('{0}').strip() if pattern.startswith('{0}') else None


def build(data, catalogs, snapshot, subdivision_kinds):
    """Use ICU names where available, then pinned registry or package translations."""
    package = read_json(data / 'localization/fr-FR.json')
    cldr = ET.parse(data / 'current/units-fr.xml')
    cldr_units = {unit.get('type'): unit_label(unit) for unit in
                  cldr.findall('.//unitLength[@type="long"]/unit')}
    subdivisions = ET.parse(data / 'current/subdivisions-fr.xml')
    cldr_subdivisions = {row.get('type'): row.text for row in
                         subdivisions.findall('.//subdivision') if not row.get('alt')}
    registry = data / 'registries'
    eu_english = package_labels(registry / 'oj-2013-524-en.xhtml')
    eu_french = package_labels(registry / 'oj-2013-524-fr.xhtml')
    by_id = {catalog.spec.standard: catalog for catalog in catalogs}
    codes = {id: {entry.code for entry in catalog.entries} for id, catalog in by_id.items()}
    sources = dict(snapshot)
    sources['3166-2'] = {entry.code: cldr_subdivisions.get(entry.code.lower().replace('-', ''))
                        for entry in by_id['3166-2'].entries}
    sources['639-5'] = {code: french for code, _, french, *_ in source_rows(data)}
    sources['numbering-systems'] = {row.get('type'): row.text for row in cldr.findall('.//types/type[@key="numbers"]')
                                    if not row.get('alt') and not row.get('scope')}
    sources['units'] = {entry.code: cldr_units.get(f'{entry.metadata["category"]}-{entry.code}')
                        for entry in by_id['units'].entries}
    sources['packaging'] = {entry.code: eu_french.get(entry.code) for entry in by_id['packaging'].entries
                            if package_spelling(eu_english.get(entry.code, '')) == package_spelling(entry.name)}
    for id, labels in package.items():
        if id not in METADATA_FEATURES and id not in by_id:
            raise ValueError(f'unknown fr-FR catalog: {id}')
        source = sources.setdefault(id, {})
        for code, value in labels.items():
            if id in codes and code not in codes[id]:
                raise ValueError(f'unknown fr-FR label: {id}/{code}')
            if source.get(code) not in (None, '↑↑↑'):
                raise ValueError(f'fr-FR package label overlaps a source: {id}/{code}')
            source[code] = value
    crosswalk = read_json(registry / 'unit-crosswalk.json')['unece_to_cldr']
    trade = sources.setdefault('trade-units', {})
    for entry in by_id['trade-units'].entries:
        if 'packaging_code' in entry.metadata:
            trade[entry.code] = sources['packaging'][entry.metadata['packaging_code']]
        elif entry.code in crosswalk:
            if entry.code in trade:
                raise ValueError(f'fr-FR trade name overlaps the CLDR crosswalk: {entry.code}')
            trade[entry.code] = sources['units'][crosswalk[entry.code]]
    results = {}
    for id, catalog in by_id.items():
        if id in CODE_LABELS:
            continue
        rows = sources[id]
        labels = {}
        for entry in catalog.entries:
            french = rows.get(entry.code)
            if french in (None, '↑↑↑'):
                if id not in PARTIAL:
                    raise ValueError(f'missing fr-FR label: {id}/{entry.code}')
            elif not french.strip() or any(char in french for char in '{}\r\n'):
                raise ValueError(f'invalid fr-FR label: {id}/{entry.code}')
            elif french != entry.name:
                labels[entry.message_id] = french
        results[id] = (catalog.spec.feature, labels)
    expected_metadata = {
        'region-level': {entry.metadata['level'] for entry in by_id['regions'].entries},
        'subdivision-kind': set(subdivision_kinds),
        'unit-category': {entry.metadata['category'] for entry in by_id['units'].entries},
        'numbering-system-kind': {'numeric', 'algorithmic'},
    }
    for id, feature in METADATA_FEATURES.items():
        labels = package[id]
        if id in expected_metadata and labels.keys() != expected_metadata[id]:
            raise ValueError(f'fr-FR metadata labels differ from enumeration: {id}')
        variants = METADATA_VARIANTS.get(id, {})
        results[id] = (feature, {
            f'iso-meta-{id}-{variants.get(code, variant_name(code))}': name
            for code, name in labels.items() if code != name
        })
    return results


def render_registration(catalogs):
    lines = [GENERATED, 'pub(super) const FRENCH_RESOURCES: &[&str] = &[\n']
    for id, (feature, rows) in sorted(catalogs.items()):
        if not rows:
            continue
        if feature:
            lines.append(f'    #[cfg(feature = "{feature}")]\n')
        lines.append(f'    include_str!("../../i18n/fr-FR/iso-types/{id}.ftl"),\n')
    lines.append('];\n')
    return ''.join(lines)


def render_resource(labels):
    return '# Generated by python3 -m tools.codegen; edit the localization inputs.\n\n' + ''.join(
        f'{key} = {name}\n' for key, name in sorted(labels.items())
    )
