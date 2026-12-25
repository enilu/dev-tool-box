"""Collect the available Cargo.lock source licenses (a superset of shipped dependencies)."""
from pathlib import Path
import os
import shutil
import tomllib
root=Path(__file__).resolve().parents[1]
output=root/'dist/licenses'
output.mkdir(parents=True,exist_ok=True)
registry=Path(os.environ.get('CARGO_HOME',Path.home()/'.cargo'))/'registry/src'
lines=['Dev Toolbox — third-party notices', '', 'This inventory includes available build, test and platform-specific dependencies.', 'Versioned original source: https://crates.io/crates/<name>/<version>', '']
for package in tomllib.loads((root/'Cargo.lock').read_text(encoding='utf-8'))['package']:
    if not package.get('source','').startswith('registry+'):
        continue
    sources=list(registry.glob(f"*/{package['name']}-{package['version']}"))
    if not sources:
        continue
    source=sources[0]
    metadata=tomllib.loads((source/'Cargo.toml').read_text(encoding='utf-8'))['package']
    lines.append(f"{package['name']} {package['version']}: {metadata.get('license','See license text')}")
    for file in source.iterdir():
        if file.is_file() and file.name.upper().startswith(('LICENSE','COPYING','NOTICE')):
            shutil.copy2(file,output/f"{package['name']}-{package['version']}-{file.name}")
    if metadata.get('license-file'):
        file=source/metadata['license-file']
        if file.is_file():
            shutil.copy2(file,output/f"{package['name']}-{package['version']}-{file.name}")
(output/'THIRD-PARTY-NOTICES.txt').write_text('\n'.join(lines),encoding='utf-8')
print(f'Packaged notices: {output}')
