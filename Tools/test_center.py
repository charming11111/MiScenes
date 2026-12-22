"""Run after cargo test and Build.ps1. Uses the generated sample config only."""
from pathlib import Path
import json
import subprocess

root = Path(__file__).resolve().parents[1]
fixture = root / 'Source/.build/center-test.json'
helper = root / 'App/MiVoice.exe'

def check(page):
    result = subprocess.run(
        [helper, '--center', page, 'test'], input=fixture.read_bytes(),
        capture_output=True, timeout=15, check=True)
    return json.loads(result.stdout)

model = json.loads(fixture.read_bytes())
first = model['apps'][0]
assert check('apps') == [dict(key=first['key'], scene=first['suggest'])]
panel = check('panel')
assert panel['layout'][:8] == model['layout'][:8]
assert panel['layout'][8] == model['options'][0]
assert panel['disabled'] == model['disabled']
print('App selection and nine-tile panel roundtrip OK')
