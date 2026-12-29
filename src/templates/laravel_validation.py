"""Laravel の `$request->validate()` と同じ形(422・message・errors)で入力を確かめる。"""
import re
from datetime import datetime

from fastapi.responses import JSONResponse


class ValidationFailed(Exception):
    def __init__(self, errors):
        super().__init__("validation failed")
        self.errors = errors

    def response(self):
        messages = [m for found in self.errors.values() for m in found]
        summary = messages[0]
        more = len(messages) - 1
        if more:
            summary += f" (and {more} more error{'s' if more > 1 else ''})"
        return JSONResponse({"message": summary, "errors": self.errors}, status_code=422)


def _is_int(v):
    return not isinstance(v, bool) and bool(re.fullmatch(r"\s*[+-]?\d+\s*", str(v)))


def _is_number(v):
    if isinstance(v, bool):
        return False
    try:
        float(v)
        return True
    except (TypeError, ValueError):
        return False


def _is_date(v):
    try:
        datetime.fromisoformat(str(v).replace("Z", "+00:00"))
        return True
    except ValueError:
        return False


def _size(v, numeric):
    if numeric and _is_number(v):
        return float(v), ""
    if isinstance(v, (list, dict)):
        return len(v), " items"
    return len(str(v)), " characters"


CHECKS = {
    "string": (lambda v: isinstance(v, str), "must be a string."),
    "integer": (_is_int, "must be an integer."),
    "numeric": (_is_number, "must be a number."),
    "boolean": (lambda v: v in (True, False, 0, 1, "0", "1"), "must be true or false."),
    "array": (lambda v: isinstance(v, (list, dict)), "must be an array."),
    "email": (lambda v: isinstance(v, str) and bool(re.fullmatch(r"[^@\s]+@[^@\s]+", v)), "must be a valid email address."),
    "url": (lambda v: isinstance(v, str) and bool(re.fullmatch(r"https?://[^\s]+", v)), "must be a valid URL."),
    "date": (_is_date, "must be a valid date."),
}


def validate(data, rules):
    data = data if isinstance(data, dict) else {}
    errors, clean = {}, {}
    for field, spec in rules.items():
        names = dict(rule.partition(":")[::2] for rule in spec)
        label = field.replace("_", " ")
        present = field in data
        value = data.get(field)
        if value == "":
            value = None
        if "required" in names and (value is None or value == [] or value == {} or (isinstance(value, str) and not value.strip())):
            errors[field] = [f"The {label} field is required."]
            continue
        if not present:
            continue
        if value is None and "nullable" in names:
            clean[field] = None
            continue
        found = [f"The {label} field {text}" for name, (check, text) in CHECKS.items() if name in names and not check(value)]
        numeric = "integer" in names or "numeric" in names
        for name in ("min", "max"):
            if name not in names or found:
                continue
            size, unit = _size(value, numeric)
            limit = float(names[name])
            if name == "min" and size < limit:
                found.append(f"The {label} field must be at least {names[name]}{unit}.")
            if name == "max" and size > limit:
                found.append(f"The {label} field must not be greater than {names[name]}{unit}.")
        if "in" in names and str(value) not in names["in"].split(","):
            found.append(f"The selected {label} is invalid.")
        if "confirmed" in names and data.get(field + "_confirmation") != value:
            found.append(f"The {label} field confirmation does not match.")
        if found:
            errors[field] = found
        else:
            clean[field] = value
    if errors:
        raise ValidationFailed(errors)
    return clean
