"""Run from the repository root after cargo build --release and mdbook build book."""
import argparse
import hashlib
from pathlib import Path
import shutil
import subprocess
import sys
import tarfile
import tempfile
import tomllib
import zipfile
from branding import installer_art

cli = argparse.ArgumentParser()
cli.add_argument("platform", choices=["windows", "linux"])
cli.add_argument("binary", type=Path)
cli.add_argument("--nsis", default="makensis")
args = cli.parse_args()
windows = args.platform == "windows"
version = tomllib.loads(Path("Cargo.toml").read_text())["workspace"]["package"]["version"]
stem = f"VoltSpace-{version}-{args.platform}-x64"
target = "x86_64-pc-windows-gnu" if windows else "x86_64-unknown-linux-gnu"
dist = Path("dist").resolve()
dist.mkdir(exist_ok=True)
outputs = []

with tempfile.TemporaryDirectory(dir="target") as tmp:
    root = Path(tmp).resolve()/stem
    root.mkdir()
    exe = root/("VoltSpace.exe" if windows else "voltspace")
    shutil.copyfile(args.binary,exe)
    exe.chmod(0o755)
    for name in ["LICENSE","THIRD_PARTY_NOTICES.md","CHANGELOG.md","RELEASE_NOTES.md",
                 "packaging/licenses/cc.txt","packaging/licenses/nsis.txt"]:
        shutil.copyfile(name,root/Path(name).name)
    shutil.copytree("book/book",root/"manual")
    for lib in ("mdbook", "clipboard", "highlight"):
        shutil.copyfile(f"packaging/licenses/{lib}.txt",root/"manual"/(lib+".txt"))
    if not (root/"manual/index.html").is_file(): raise ValueError("Missing manual")
    for folder in ["examples","models","components","localization","icons","shaders"]:
        shutil.copytree("assets/"+folder,root/"assets"/folder)
    subprocess.run([sys.executable,"packaging/notices.py",target,str(root)],check=True)
    if windows:
        # Reserve space for the uninstaller and allocation rounding.
        size = sum((f.stat().st_size + 4095) // 4096 * 4096
                   for f in root.rglob("*") if f.is_file()) + 2_000_000
        if size > 1_500_000_000:
            raise ValueError(f"Windows installation exceeds 1.5 GB ({size} bytes)")
        print(f"Windows installation budget including overhead: {size:,} bytes")
        installer_art(root.parent)
        archive = dist/(stem+"-portable.zip")
        with zipfile.ZipFile(archive,"w",zipfile.ZIP_DEFLATED) as z:
            for file in sorted(root.rglob("*")):
                if file.is_file(): z.write(file,file.relative_to(root.parent))
        installer = dist/(stem+"-setup.exe")
        # Only remove files from this package. User-created projects must survive.
        uninstall = root.parent/"remove.nsh"
        with uninstall.open("w",encoding="utf-8") as f:
            for file in sorted(root.rglob("*"),reverse=True):
                op="RMDir" if file.is_dir() else "Delete"
                print(f'{op} "$INSTDIR\\{file.relative_to(root)}"',file=f)
        subprocess.run([args.nsis,"/V2","/INPUTCHARSET","UTF8",f"/DVERSION={version}",f"/DROOT={root}",
                        f"/DART={root.parent}",f"/DSIZEKB={size//1024}",f"/DSIZEMB={(size+999999)//1000000}",
                        f"/DOUTPUT={installer}",f"/DREMOVE={uninstall}","packaging/setup.nsi"],check=True)
        outputs.append(installer)
    else:
        archive = dist/(stem+".tar.gz")
        def metadata(entry):
            entry.uid = entry.gid = 0
            entry.uname = entry.gname = "root"
            entry.mode = 0o755 if entry.isdir() or entry.name==stem+"/voltspace" else 0o644
            return entry
        with tarfile.open(archive,"w:gz") as t:
            t.add(root,arcname=stem,filter=metadata)
        with tarfile.open(archive) as t:
            if not (t.getmember(stem+"/voltspace").mode & 0o111):
                raise ValueError("Missing executable mode")
    outputs.append(archive)
with (dist/(stem+".sha256")).open("w",encoding="ascii",newline="\n") as f:
    for file in outputs:
        with file.open("rb") as stream:
            print(hashlib.file_digest(stream,"sha256").hexdigest(),file.name,sep="  ",file=f)
