"""Copy a 0.5 portable workspace into a fresh directory. Never overwrite an existing workspace."""
import hashlib
import json
import shutil
import sqlite3
import sys
from pathlib import Path

src, dest = [Path(arg).resolve() for arg in sys.argv[1:]]
if dest == src or src in dest.parents or (dest / 'library').exists() or (dest / 'data').exists():
    raise SystemExit("Choose a new, empty destination directory")

def hashes(root):
    def digest(file):
        sha = hashlib.sha256()
        with file.open("rb") as stream:
            for chunk in iter(lambda: stream.read(1024*1024), b""):
                sha.update(chunk)
        return sha.digest()
    return {file.relative_to(root): digest(file) for file in root.rglob("*") if file.is_file()}

original = sqlite3.connect((src / 'data/workspace.db').as_uri() + '?mode=ro', uri=True)
(dest / 'data').mkdir(parents=True)
copy = sqlite3.connect(dest / 'data/workspace.db')
original.backup(copy)
assert copy.execute('PRAGMA integrity_check').fetchone() == ('ok',)
shutil.copytree(src / 'library', dest / 'library')
query = 'SELECT revision, body FROM workspace WHERE id=1'
revision, body = copy.execute(query).fetchone()
assert (revision, body) == original.execute(query).fetchone(), 'Source changed while copying'
assert hashes(src / 'library') == hashes(dest / 'library'), 'Mismatched copies'
workspace = json.loads(body)
managed = [f for f in workspace['files'] if f.get('managed')]
for info in managed:
    rel = Path(info['path'])
    assert not rel.is_absolute() and rel.parts[0] == 'library' and '..' not in rel.parts
    assert (dest / rel).is_file(), 'Missing managed file'
print('Snapshot verified', revision, 'managed files', len(managed), 'todos',len(workspace['todos']))
original.close()
copy.close()
