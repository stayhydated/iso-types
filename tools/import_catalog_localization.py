"""Import pinned CLDR subdivisions and iso-codes translation catalogs."""

import argparse
import hashlib
from io import BytesIO
import json
from pathlib import Path
import subprocess
from zipfile import ZIP_DEFLATED, ZipFile, ZipInfo

from .codegen import localization
from .codegen.catalog import read_json
from .codegen.output import ROOT, OutputPlan
from .codegen.policy import locale_parents


def digest(data: bytes) -> str:
    return hashlib.sha256(data).hexdigest()


def archive(members: dict[str, bytes]) -> bytes:
    buffer = BytesIO()
    with ZipFile(buffer, 'w', compression=ZIP_DEFLATED) as file:
        for name, data in sorted(members.items()):
            file.writestr(ZipInfo(name), data, compress_type=ZIP_DEFLATED)
    return buffer.getvalue()


def import_subdivisions(data, source, configured, provenance, plan, *, parents=None):
    parent = provenance['files']['numbering-locales.zip']
    if digest(source) != parent['source_archive_sha256']:
        raise ValueError('use the CLDR core.zip pinned by numbering-locales.zip')
    if parents is None:
        parents = locale_parents(data)
    locales = {
        parent for tag, options in configured.items()
        for parent in localization.locale_chain(localization.cldr_locale(tag, options), parents)
    }
    with ZipFile(BytesIO(source)) as file:
        members = {
            name: file.read(name)
            for locale in locales
            if (name := f'common/subdivisions/{locale}.xml') in file.NameToInfo
        }
    output = archive(members)
    name = 'catalog-subdivisions.zip'
    provenance['files'][name] = {
        'url': parent['url'],
        'release': parent['release'],
        'license': 'Unicode-3.0',
        'sha256': digest(output),
        'source_archive_sha256': digest(source),
        'selection': 'Complete common/subdivisions XML files in configured catalog locale chains.',
    }
    plan.add(data / 'registries' / name, output)


def iso_revision(checkout: Path) -> str:
    return subprocess.check_output(
        ['git', '-C', str(checkout), 'rev-parse', 'HEAD'], encoding='ascii',
    ).strip()


def import_gettext(data, checkout, configured, provenance, plan, *, revision):
    tracked = set(subprocess.check_output(
        ['git', '-C', str(checkout), 'ls-tree', '-r', '--name-only', revision,
         '--', 'iso_3166-2', 'iso_639-5'], encoding='utf-8',
    ).splitlines())
    locales = {
        locale for tag, options in configured.items()
        for locale in localization.gettext_locales(tag, options)
    }
    members = {}
    hashes = {}
    for standard in ['3166-2', '639-5']:
        for locale in sorted(locales):
            key = f'iso_{standard}/{locale}.po'
            if key in tracked:
                source = subprocess.check_output(['git', '-C', str(checkout), 'show', f'{revision}:{key}'])
                members[key.removesuffix('.po') + '.mo'] = subprocess.check_output(
                    ['msgfmt', '-o', '-', '-'], input=source,
                )
                hashes[key] = digest(source)
    name = 'catalog-gettext.zip'
    output = archive(members)
    plan.add(data / 'registries' / name, output)
    plan.add(data / 'registries/iso_639-5.json', subprocess.check_output(
        ['git', '-C', str(checkout), 'show', f'{revision}:data/iso_639-5.json'],
    ))
    provenance['files'][name] = {
        'url': 'https://salsa.debian.org/iso-codes-team/iso-codes',
        'revision': revision,
        'license': 'LGPL-2.1-or-later',
        'sha256': digest(output),
        'source_sha256': hashes,
        'selection': 'GNU msgfmt catalogs for ISO 3166-2 and 639-5 in the configured locale chains.',
    }
    provenance['files']['iso_639-5.json'] = {
        'url': f'https://salsa.debian.org/iso-codes-team/iso-codes/-/raw/{revision}/data/iso_639-5.json',
        'revision': revision,
        'license': 'LGPL-2.1-or-later',
        'sha256': digest(plan.files[data / 'registries/iso_639-5.json']),
    }


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--cldr', type=Path, help='pinned CLDR core.zip')
    parser.add_argument('--iso-codes', type=Path, help='pinned iso-codes checkout, compiled with GNU msgfmt')
    args = parser.parse_args()
    if not (args.cldr or args.iso_codes):
        parser.error('provide --cldr or --iso-codes')
    data = ROOT / 'data'
    path = data / 'registries/provenance.json'
    provenance = read_json(path)
    configured = localization.targets(data)
    plan = OutputPlan()
    if args.cldr:
        import_subdivisions(data, args.cldr.read_bytes(), configured, provenance, plan)
    if args.iso_codes:
        import_gettext(data, args.iso_codes, configured, provenance, plan,
                       revision=iso_revision(args.iso_codes))
    plan.add(path, json.dumps(provenance, ensure_ascii=False, indent=2) + '\n')
    plan.apply(check=False)


if __name__ == '__main__':
    main()
