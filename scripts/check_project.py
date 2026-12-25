"""Check the publishable source inventory, documentation links and version consistency."""
from pathlib import Path
import re
import subprocess
import tomllib

ROOT = Path(__file__).resolve().parents[1]


def main():
    files = subprocess.check_output(
        ['git', 'ls-files', '--cached', '--others', '--exclude-standard', '-z'], cwd=ROOT
    ).decode('utf-8').split('\0')
    files = sorted(set(f for f in files if f))
    errors = []

    for name in files:
        p = ROOT / name
        if not p.is_file():
            continue
        if p.suffix.lower() in {'.jks', '.keystore', '.dpapi', '.p12', '.pem', '.key', '.apk', '.exe', '.so', '.dll'}:
            errors.append(f'Private/generated artifact in source inventory: {name}')
        if name.startswith(('dist/', 'target/', 'runtime/', 'artifacts/', 'vendor/')):
            errors.append(f'Local output in source inventory: {name}')
        if p.suffix == '.md':
            for link in re.findall(r'\]\(([^)]+)\)', p.read_text(encoding='utf-8')):
                link = link.split('#', 1)[0].split(' "', 1)[0]
                if link and not re.match(r'[a-z]+:', link) and not (p.parent / link).exists():
                    errors.append(f'Broken link in {name}: {link}')

    desktop_toml = tomllib.loads((ROOT / 'apps/desktop/Cargo.toml').read_text(encoding='utf-8'))
    core_toml = tomllib.loads((ROOT / 'crates/toolbox-core/Cargo.toml').read_text(encoding='utf-8'))
    version = desktop_toml['package']['version']
    if core_toml['package']['version'] != version:
        errors.append('apps/desktop and crates/toolbox-core versions differ')

    installer = (ROOT / 'installer/windows/DevToolbox.iss').read_text(encoding='utf-8')
    if f'#define AppVersion "{version}"' not in installer:
        errors.append('Inno Setup AppVersion does not match Cargo.toml version')
    if '#define AppIdentity "DevToolbox.Desktop"' not in installer:
        errors.append('Windows installer must default to AppIdentity DevToolbox.Desktop')

    main_rs = (ROOT / 'apps/desktop/src/main.rs').read_text(encoding='utf-8')
    if f'DEV TOOLBOX / {version}' not in main_rs:
        errors.append('apps/desktop/src/main.rs footer version does not match Cargo.toml version')

    install_notes = (ROOT / 'installer/windows/INSTALL-NOTES.txt').read_text(encoding='utf-8')
    if f'Dev Toolbox {version}' not in install_notes:
        errors.append('installer/windows/INSTALL-NOTES.txt version does not match Cargo.toml version')

    verify_py = (ROOT / 'scripts/Verify-Windows.py').read_text(encoding='utf-8')
    parts = ','.join(version.split('.'))
    if f'==({parts})' not in verify_py:
        errors.append('scripts/Verify-Windows.py version assertion does not match Cargo.toml version')

    for required in ['README.md', 'CHANGELOG.md', 'LICENSE', 'docs/RELEASING.md']:
        if not (ROOT / required).is_file():
            errors.append(f'Missing required file: {required}')

    if errors:
        raise SystemExit('\n'.join(errors))
    print(f'PASS: {len(files)} source files; documentation links, inventory and version {version} verified')


if __name__ == '__main__':
    main()
