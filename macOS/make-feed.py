"""Generate and sign an update from two sets of macOS ZIPs.
Windows release host: pip install bsdiff4 pynacl pywin32
Usage: python make-feed.py previous-dir new-dir output-dir release-tag
The DPAPI-protected Ed25519 seed must match MacReleaseKey in the new app.
"""
import base64, hashlib, json, os, pathlib, plistlib, sys, zipfile
import bsdiff4, nacl.signing, win32crypt

P = pathlib.Path
old, new, out = map(P, sys.argv[1:4])
out.mkdir(parents=True, exist_ok=True)
base = 'https://github.com/charming11111/MiScenes/releases/download/' + sys.argv[4] + '/'
secret = P(os.environ['LOCALAPPDATA']) / 'MiScenes-Signing' / 'mac-feed.dpapi'
key = nacl.signing.SigningKey(win32crypt.CryptUnprotectData(secret.read_bytes(), None, None, None, 1)[1])


def digest(data):
    return hashlib.sha256(data).hexdigest()


def encode(data):
    return base64.b64encode(data).decode('ascii')


def files(path):
    with zipfile.ZipFile(path, metadata_encoding='utf-8') as z:
        return {n: z.read(n) for n in z.namelist() if not n.endswith('/') and '/._' not in n}


for arch in ('arm64', 'x86_64'):
    name = 'MiScenes-' + arch + '.zip'
    prev, curr = files(old / name), files(new / name)
    app = 'MiScenes.app/Contents/'
    exe = app + 'MacOS/MiScenes'
    info = app + 'Info.plist'
    src = int(plistlib.loads(prev[info])['CFBundleVersion'])
    target = plistlib.loads(curr[info])
    build = int(target['CFBundleVersion'])
    if build <= src or target['MacReleaseKey'] != encode(bytes(key.verify_key)):
        raise ValueError('Version or signer mismatch')
    blob = (new / name).read_bytes()
    release = dict(arch=arch, version=target['CFBundleShortVersionString'], build=build,
                   size=len(blob), sha256=digest(blob), url=base + name)
    binary = bsdiff4.diff(prev[exe], curr[exe])
    if bsdiff4.patch(prev[exe], binary) != curr[exe]:
        raise ValueError('Reconstruction mismatch')
    path = out / f'MiScenes-{src}-{build}-{arch}.delta.zip'
    with zipfile.ZipFile(path, 'w', compression=zipfile.ZIP_DEFLATED) as z:
        for n, data in sorted(curr.items()):
            if n != exe:
                z.writestr(n, data)
        z.writestr('binary.patch', binary)
    delta = path.read_bytes()
    if len(delta) < len(blob):
        release['delta'] = {'from': src, 'source': digest(prev[exe]), 'result': digest(curr[exe]),
                            'size': len(delta), 'sha256': digest(delta), 'url': base + path.name}
    body = json.dumps(release, sort_keys=True).encode()
    signature = key.sign(body).signature
    key.verify_key.verify(body, signature)
    (out / (arch + '.json')).write_text(json.dumps(dict(content=encode(body), signature=encode(signature))) + '\n', encoding='ascii')
    print(arch, len(blob), len(delta))
