"""Bind verification to the bytes actually read, including upstream code pins."""
import hashlib
import json
from pathlib import Path


class PinnedInputs:
    def __init__(self):
        self._pins = {}

    def _record(self, path, fingerprint):
        previous = self._pins.setdefault(str(path), fingerprint)
        if previous != fingerprint:
            raise ValueError(f'verification input changed: {path}')
        return fingerprint

    def _capture(self, path):
        path = Path(path).absolute()
        raw = path.read_bytes()
        return raw, self._record(path, hashlib.sha256(raw).hexdigest())

    def capture_digest(self, path):
        """Pin a file whose bytes are not needed by the caller."""
        path = Path(path).absolute()
        with path.open('rb') as stream:
            fingerprint = hashlib.file_digest(stream, 'sha256').hexdigest()
        return self._record(path, fingerprint)

    def read(self, path):
        raw, _ = self._capture(path)
        return json.loads(raw)

    def require(self, path, expected):
        actual = self.capture_digest(path)
        if actual != expected:
            raise ValueError(f'verification input differs from qualified fingerprint: {path}')

    def check(self):
        for path in self._pins:
            self.capture_digest(path)

    def fingerprint(self, path):
        if str(Path(path).absolute()) not in self._pins:
            raise ValueError('input was not captured before publication')
        return self.capture_digest(path)

    @property
    def entries(self):
        return dict(self._pins)
