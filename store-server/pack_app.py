#!/usr/bin/env python3
import argparse, hashlib, json, os, zipfile, configparser, io, time
from pathlib import Path

def sha256_file(p):
    h=hashlib.sha256()
    with open(p,'rb') as f:
        for c in iter(lambda:f.read(65536), b''): h.update(c)
    return h.hexdigest()

def make_appinfo(meta):
    cfg = configparser.ConfigParser()
    cfg['app'] = {k:str(v) for k,v in meta.items()}
    buf = io.StringIO(); cfg.write(buf); return buf.getvalue().encode('utf-8')

def main():
    ap = argparse.ArgumentParser()
    ap.add_argument('src_dir')
    ap.add_argument('--id', required=True)
    ap.add_argument('--name', required=True)
    ap.add_argument('--version', required=True)
    ap.add_argument('--category', default='Apps')
    ap.add_argument('--arch', default='emu86', choices=['emu86','djgpp_pm'])
    ap.add_argument('--install-dir', required=True)
    ap.add_argument('--executable', required=True)
    ap.add_argument('--args', default='')
    ap.add_argument('--catalog', default='store-server/public/catalog.json')
    ap.add_argument('--outdir', default='store-server/public/packages')
    args = ap.parse_args()
    src = Path(args.src_dir)
    outdir = Path(args.outdir); outdir.mkdir(parents=True, exist_ok=True)
    zip_name = f"{args.id}-{args.version}.zip"
    zip_path = outdir / zip_name
    meta = dict(id=args.id,name=args.name,version=args.version,category=args.category,arch=args.arch,
                install_dir=args.install_dir,executable=args.executable,args=args.args)
    # ZIP STORE/DEFLATE (no Zip64)
    with zipfile.ZipFile(zip_path, 'w', compression=zipfile.ZIP_STORED, allowZip64=False) as z:
        z.writestr('APPINFO.INI', make_appinfo(meta))
        for p in sorted(src.rglob('*')):
            if p.is_file():
                arc = p.relative_to(src).as_posix()
                z.write(p, arc)
    size = zip_path.stat().st_size
    sha = sha256_file(zip_path)
    catalog_path = Path(args.catalog)
    cat = {"name":"L-SYSTEM DOS Store","version":1,"packages":[]}
    if catalog_path.exists():
        cat = json.loads(catalog_path.read_text())
    entry = meta | {"size_bytes":size,"sha256":sha,"download_url":f"/packages/{zip_name}"}
    cat['packages'] = [p for p in cat.get('packages',[]) if p.get('id')!=args.id]
    cat['packages'].append(entry)
    catalog_path.parent.mkdir(parents=True, exist_ok=True)
    catalog_path.write_text(json.dumps(cat, indent=2, ensure_ascii=False) + "\n")
    print(f"OK {zip_path} size={size} sha256={sha}")

if __name__ == '__main__':
    main()
