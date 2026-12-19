"""One update decision for the host and the staged Mac guest.

The guest cannot import the host controller. Let the host keep its own
refusal type while the guest uses an ordinary value error.
"""

import re


def version(tag, *, error=ValueError):
    """Order the repository's stable, RC and dev tags by SemVer precedence.

The limited release grammar prevents tags from becoming arbitrary Git options
or URL paths. Numeric components have no ambiguous leading-zero spelling.
"""
    number = r'(0|[1-9][0-9]*)'
    match = re.fullmatch(r'v' + number + r'\.' + number + r'\.' + number
                         + r'(?:-(rc|dev)\.' + number + r')?', tag)
    if not match:
        raise error('use an exact stable, rc.N or dev.N release tag')
    major, minor, patch, kind, sequence = match.groups()
    return (int(major), int(minor), int(patch), int(kind is None), kind or '', int(sequence or 0))


def update_path(candidate, latest, supports_override, *, error=ValueError):
    """Choose from the observed public default and the actual old app's capability."""
    target, promoted = version(candidate, error=error), version(latest, error=error)
    if promoted[3] != 1 or target < promoted:
        raise error('public default changed beyond this candidate; inspect and replan')
    return ('ordinary' if latest == candidate else
            'override' if target[3] == 1 and supports_override else 'manual')
