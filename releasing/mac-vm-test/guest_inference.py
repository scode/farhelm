"""Set up the disposable guest's Codex provider and check it from inside the guest.

The coordinator sends this module over stdin before the helper bundle exists.
The primary Mac also sends it to Linux over pinned SSH during preflight. Keep
imports usable with just the guest's Python standard library.
"""

import http.client
import json
import os
from pathlib import Path
import re
import stat
import subprocess
import tempfile
import tomllib


ENV_KEY = 'BRICK_INFERENCE_TOKEN'
CONFIG_LIMIT = 1024 * 1024
CATALOG_LIMIT = 4 * 1024 * 1024


def configure(control, role, port, token, cli, python):
    """Configure one ready clone under the caller's Control.locked() lease.

    Control journals argv. Only stdin may contain the disposable capability.
    Guest errors and HTTP responses are private too.
    """
    from control import Refused

    if role not in ('mac', 'linux'):
        raise Refused('only primary Mac and Linux clones run Codex')
    source = Path(__file__).read_text()
    bootstrap = 'import json,sys; source,port,token,cli=json.load(sys.stdin); exec(source); install(port,token,cli)'
    try:
        control.mutate(['exec', '-i', control.owned(role), python, '-I', '-c', bootstrap],
                       'Configure disposable Codex provider and check the guest model catalog.',
                       input=json.dumps([source, port, token, cli]).encode(), capture_output=True)
    except subprocess.CalledProcessError as error:
        # Tart can add diagnostics. Only project a short allowlisted reason
        # back into the owner's failure message, never raw guest output.
        match = re.search(rb'brick-setup=(config|catalog|write|http-[0-9]{3})\b', error.stderr or b'')
        stage = match[1].decode() if match else 'interpreter or transport'
        raise Refused(f'{role} guest provider setup failed at {stage}') from None


def _provider(port):
    """Both Codex launch paths must use the same loopback-only Responses endpoint."""
    if type(port) is not int or not 1 <= port <= 65535:
        raise ValueError('invalid guest relay port')
    url = f'http://127.0.0.1:{port}'
    return dict(name='OpenAI', base_url=url, wire_api='responses', supports_websockets=False,
                requires_openai_auth=False, model_catalog_url=url + '/models')


def _read(directory, env, *, installed):
    """Read a bounded config without following links or opening any login file.

    Clean bases attest to the absence of stored logins. Catch a stale copy,
    a changed credential store or an alternate home before trusting the file.
    """
    if any(env.get(key) for key in ('CODEX_HOME', 'CODEX_API_KEY', 'OPENAI_API_KEY', 'OPENAI_BASE_URL',
                                    'OPENAI_API_BASE', 'CODEX_ACCESS_TOKEN')):
        raise ValueError('unexpected guest Codex environment')
    if os.path.lexists(directory):
        info = directory.lstat()
        if (not stat.S_ISDIR(info.st_mode) or info.st_uid != os.getuid() or info.st_mode & 0o002
                or (installed and stat.S_IMODE(info.st_mode) != 0o700)):
            raise ValueError('unsafe guest Codex directory')
        if not installed and info.st_mode & 0o020:
            # A private user group and umask 002 can leave the directory
            # group-writable. Tighten it before inspecting any contents.
            directory.chmod(0o700)
    if os.path.lexists(directory / 'auth.json'):
        raise ValueError('unexpected Codex login')
    path = directory / 'config.toml'
    if not installed and not os.path.lexists(path):
        return '', {}
    info = path.lstat()
    if (not stat.S_ISREG(info.st_mode) or info.st_uid != os.getuid() or info.st_nlink != 1
            or info.st_mode & 0o022 or info.st_size > CONFIG_LIMIT
            or (installed and stat.S_IMODE(info.st_mode) != 0o600)):
        raise ValueError('unsafe guest Codex configuration')
    text = path.read_bytes().decode()
    config = tomllib.loads(text)
    if (any(key in config for key in ('profile', 'profiles', 'openai_base_url', 'model_catalog_json',
                                      'forced_login_method', 'openai_api_key'))
            or config.get('cli_auth_credentials_store', 'file') != 'file'):
        raise ValueError('conflicting guest Codex configuration')
    return text, config


def _checked(config):
    """Trust only the exact provider shape we install, even after Codex has updated trust entries."""
    provider = config['model_providers']['brick']
    port = int(provider['base_url'].rsplit(':', 1)[1])
    token = provider['experimental_bearer_token']
    expected = dict(_provider(port), experimental_bearer_token=token)
    if (config['model_provider'] != 'brick' or config['features']['api_key_model_discovery'] is not True
            or config['model_providers'] != {'brick': expected}
            or provider['supports_websockets'] is not False or provider['requires_openai_auth'] is not False
            or not re.fullmatch(r'[a-zA-Z0-9_-]{1,256}', token)):
        raise ValueError('invalid guest Codex provider')
    return port, token


def _merge(text, config, port, token):
    """Preserve base settings byte for byte, including project trust and comments.

    TOML keys belong to the last table header. Reparse the entire result and
    compare it with the intended settings before publishing a capability.
    """
    if 'model_provider' in config or 'model_providers' in config:
        if _checked(config) != (port, token):
            raise ValueError('different guest provider already configured')
        return text
    provider = dict(_provider(port), experimental_bearer_token=token)
    features = config.get('features', {})
    if 'api_key_model_discovery' not in features:
        flag = 'api_key_model_discovery = true\n'
        if 'features' in config:
            header = re.search(r'(?m)^[ \t]*\[[ \t]*features[ \t]*\][ \t]*(?:#.*)?\r?$', text)
            if not header:
                raise ValueError('unsupported guest features table')
            text = text[:header.end()] + '\n' + flag + text[header.end():]
        else:
            text += '\n[features]\n' + flag
    merged = 'model_provider = "brick"\n' + text + '\n[model_providers.brick]\n'
    merged += ''.join(f'{key} = {json.dumps(value)}\n' for key, value in provider.items())
    actual = tomllib.loads(merged)
    if len(merged.encode()) > CONFIG_LIMIT or actual != dict(
            config, model_provider='brick', model_providers={'brick': provider},
            features=dict(features, api_key_model_discovery=True)):
        raise ValueError('cannot preserve guest Codex configuration')
    _checked(actual)
    return merged


def _catalog(port, token, cli):
    """Check the tunnel from the client side. Never follow redirects or ambient HTTP proxies."""
    # Some providers reject a bare /models request. Ask for the catalog
    # that this guest's CLI will actually see, even on mixed-version pairs.
    version = subprocess.run([cli, '--version'], check=True, capture_output=True,
                             text=True, timeout=10).stdout.strip()
    match = re.fullmatch(r'codex-cli ([a-zA-Z0-9._+-]+)', version)
    if not match:
        raise ValueError('unexpected Codex version')
    # Only retry a read-only catalog request, before any agent action.
    # Keep both attempts within the Tart command's 30-second budget.
    for attempt in range(2):
        try:
            _fetch(port, token, match[1])
            return version
        except (OSError, http.client.HTTPException):
            if attempt:
                raise


def _fetch(port, token, version):
    """Return only after validating the catalog. Keep upstream diagnostics out of evidence."""
    connection = http.client.HTTPConnection('127.0.0.1', port, timeout=8)
    try:
        connection.request('GET', '/models?client_version=' + version, headers={'Authorization': 'Bearer ' + token})
        response = connection.getresponse()
        if response.status in (502, 503, 504):
            raise ConnectionError('temporary catalog failure')
        if response.status != 200:
            raise SystemExit(f'brick-setup=http-{response.status}')
        body = response.read(CATALOG_LIMIT + 1)
        if len(body) > CATALOG_LIMIT:
            raise ValueError('oversized relay catalog')
        models = json.loads(body)['models']
        if not isinstance(models, list) or not models or not all(
                isinstance(row.get('slug'), str) and row['slug'].strip() for row in models):
            raise ValueError('invalid relay catalog')
    finally:
        connection.close()


def install(port, token, cli):
    """Only a successful catalog check may replace the guest's default configuration."""
    stage = 'config'
    try:
        directory = Path.home() / '.codex'
        text, config = _read(directory, os.environ, installed=False)
        merged = _merge(text, config, port, token)
        stage = 'catalog'
        _catalog(port, token, cli)
        stage = 'write'
        directory.mkdir(mode=0o700, exist_ok=True)
        directory.chmod(0o700)
        with tempfile.NamedTemporaryFile(dir=directory, delete=False) as output:
            try:
                output.write(merged.encode())
                output.close()
                os.replace(output.name, directory / 'config.toml')
            finally:
                Path(output.name).unlink(missing_ok=True)
        if _checked(_read(directory, os.environ, installed=True)[1]) != (port, token):
            raise ValueError('guest configuration changed')
    except Exception:
        raise SystemExit('brick-setup=' + stage) from None


def native_settings():
    """Supply explicit overrides for --ignore-user-config, with the capability only in the child's environment."""
    try:
        port, token = _checked(_read(Path.home() / '.codex', os.environ, installed=True)[1])
    except Exception:
        raise RuntimeError('guest Codex provider missing or unsafe') from None
    values = {'model_provider': 'brick', 'features.api_key_model_discovery': True}
    values.update({'model_providers.brick.' + key: value for key, value in dict(_provider(port), env_key=ENV_KEY).items()})
    return values, {ENV_KEY: token}


def linux_probe():
    """The preflight receipt records CLI readiness and live catalog access, never the provider or response."""
    try:
        version = _catalog(*_checked(_read(Path.home() / '.codex', os.environ, installed=True)[1]), 'codex')
        print(json.dumps(dict(cli=version, relay_catalog=True)))
    except Exception:
        raise SystemExit('Linux guest Codex readiness failed') from None
