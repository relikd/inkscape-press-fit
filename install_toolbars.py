#!/usr/bin/env python3
import sys
from argparse import ArgumentParser
from pathlib import Path


parser = ArgumentParser()
parser.add_argument('user_path', type=Path, help='Path to INK_USER')
parser.add_argument('system_path', type=Path, help='Path to INK_SYSTEM')
args = parser.parse_args()

INK_USER: Path = args.user_path
INK_SYSTEM: Path = args.system_path

if (INK_SYSTEM / 'preferences.xml').exists():
    print('ERROR: Maybe you switched argument order? '
          'First user-path, then system-path.', file=sys.stderr)
    exit(1)

if not (INK_USER / 'preferences.xml').exists():
    print('ERROR: User-path is not valid.', file=sys.stderr)
    exit(1)

if not ((INK_SYSTEM / 'ui').is_dir() and (INK_SYSTEM / 'extensions').is_dir()):
    print('ERROR: System-path is not valid.', file=sys.stderr)
    exit(1)

SCRIPT_DIR = Path(__file__).parent

for ui_file in (SCRIPT_DIR / 'ui').glob('*.ui'):
    name = ui_file.name
    snippet = ui_file.read_bytes().strip()
    if not snippet.startswith(b'<!--') or not snippet.endswith(b'-->'):
        print('ERROR: Snippets must start and end with comment.',
              file=sys.stderr)
        exit(1)

    start, end = snippet.find(b'-->') + 3, snippet.rfind(b'<!--')
    if start > end:
        print('ERROR: Snippets must start and end with comment.',
              file=sys.stderr)
        exit(1)

    if (INK_USER / 'ui' / name).exists():
        data = (INK_USER / 'ui' / name).read_bytes()
    else:
        data = (INK_SYSTEM / 'ui' / name).read_bytes()

    # find previous copy
    prefix, suffix = snippet[:start], snippet[end:]
    start, end = data.rfind(prefix), data.rfind(suffix)
    if end != -1:
        end += len(suffix)

    # if not, find position where to insert
    if start == -1 or end == -1:
        idx = data.rfind(b'</object>')
        # ignore whitespace and skip to start of line
        while idx > 0 and data[idx - 1] in (9, 32):  # space tab
            idx -= 1
        start, end = idx, idx
        snippet += b'\n'

    old_data = data[start:end]
    if b'<!--keep-->' in old_data:
        print(f'ui/{name}: skipped.')
        continue

    if old_data != snippet:
        new_data = data[:start] + snippet + data[end:]
        (INK_USER / 'ui' / name).write_bytes(new_data)
        print(f'ui/{name}: written.')
    else:
        print(f'ui/{name}: up-to-date.')
