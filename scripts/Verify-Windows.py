"""Verify the shipped PE, GUI subsystem and each embedded ICO frame."""
from pathlib import Path
import struct
import pefile
root=Path(__file__).resolve().parents[1]
exe=root/'dist/windows/DevToolbox.exe'
icon=(root/'apps/desktop/resources/dev-toolbox-icon.ico').read_bytes()
pe=pefile.PE(str(exe), fast_load=True)
pe.parse_data_directories(directories=[pefile.DIRECTORY_ENTRY['IMAGE_DIRECTORY_ENTRY_RESOURCE'], pefile.DIRECTORY_ENTRY['IMAGE_DIRECTORY_ENTRY_IMPORT']])
assert pe.FILE_HEADER.Machine==0x8664, 'Expected Windows x64'
assert pe.OPTIONAL_HEADER.Subsystem==2, 'Release must not open a console'
resources={entry.id:entry for entry in pe.DIRECTORY_ENTRY_RESOURCE.entries}
assert 3 in resources and 14 in resources and 16 in resources, 'Missing icon/version resources'
group=next(e for e in resources[14].directory.entries if e.id==1).directory.entries[0].data.struct
group=pe.get_data(group.OffsetToData,group.Size)
count=struct.unpack_from('<H',group,4)[0]
assert count==struct.unpack_from('<H',icon,4)[0]
frames={e.id:e for e in resources[3].directory.entries}
for index in range(count):
    ico_entry=struct.unpack_from('<BBBBHHII',icon,6+index*16)
    group_entry=struct.unpack_from('<BBBBHHIH',group,6+index*14)
    # Windows RC normalizes an unspecified ICO planes value (0) to 1.
    assert ico_entry[:4]==group_entry[:4] and ico_entry[5:7]==group_entry[5:7], 'ICO frame metadata mismatch'
    assert group_entry[4]==max(1,ico_entry[4]), 'Unexpected icon plane count'
    resource=frames[group_entry[7]].directory.entries[0].data.struct
    actual=pe.get_data(resource.OffsetToData,resource.Size)
    assert actual==icon[ico_entry[7]:ico_entry[7]+ico_entry[6]], 'Embedded icon differs from approved design'
info=pe.VS_FIXEDFILEINFO[0]
assert (info.FileVersionMS>>16,info.FileVersionMS&0xffff,info.FileVersionLS>>16)==(0,2,0)
imports=[entry.dll.decode().lower() for entry in getattr(pe,'DIRECTORY_ENTRY_IMPORT',[])]
assert not any(name.startswith(('vcruntime','msvcp')) for name in imports), 'Unexpected redistributable runtime dependency'
print(f'PASS: x64 GUI executable; approved icon ({count} frames); version 0.2.0; no VC runtime DLL requirement')
print(f'Executable bytes: {exe.stat().st_size}')
