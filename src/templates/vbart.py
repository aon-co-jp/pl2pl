"""VBA から変換したコードが使う小さな実行部品 / Small runtime for code converted from VBA.

Excel の表はメモリ上の仮の表(`xl`)、Access のデータベースは SQLite(`db`)に置き換える。
Excel sheets become an in-memory sheet (`xl`) and the Access database becomes SQLite (`db`).
"""
import calendar
import math
import os
import re
import sqlite3
from datetime import datetime, timedelta
from decimal import ROUND_HALF_UP, Decimal


def text(v) -> str:
    """VBA の文字列化(整数になる小数は整数の形)/ VBA-like string conversion."""
    if v is None:
        return ""
    if isinstance(v, VBDate):
        # 日本語の Windows の既定の形 / The default form on Japanese Windows
        day = f"{v:%Y/%m/%d}"
        return day if (v.hour, v.minute, v.second) == (0, 0, 0) else f"{day} {v.hour}:{v:%M:%S}"
    if isinstance(v, bool):
        return "True" if v else "False"
    if isinstance(v, float) and v.is_integer():
        return str(int(v))
    return str(v)


def cat(a, b) -> str:
    return text(a) + text(b)


def idiv(a, b) -> int:
    """`\\` 演算子: 両辺を丸めてから0方向へ切り捨てる。"""
    x, y = round(a), round(b)
    q = abs(x) // abs(y)
    return q if (x < 0) == (y < 0) else -q


def mod(a, b) -> int:
    x, y = round(a), round(b)
    return x - y * idiv(x, y)


def and_(a, b):
    return (a and b) if isinstance(a, bool) and isinstance(b, bool) else int(a) & int(b)


def or_(a, b):
    return (a or b) if isinstance(a, bool) and isinstance(b, bool) else int(a) | int(b)


def not_(a):
    return (not a) if isinstance(a, bool) else ~int(a)


class VBError(Exception):
    """`Err.Raise` で起こすエラー / Raised by `Err.Raise`."""

    def __init__(self, number, source=None, description=None):
        super().__init__(description or f"error {number}")
        self.number = number
        self.source = source or ""
        self.description = description or "Application-defined or object-defined error"


class _Err:
    """VBA の `Err`。番号は主なものだけ合わせる(ほかは -1)/ Only common numbers match VBA; others are -1."""

    KNOWN = (
        (ZeroDivisionError, 11, "Division by zero"),
        (OverflowError, 6, "Overflow"),
        (IndexError, 9, "Subscript out of range"),
        (TypeError, 13, "Type mismatch"),
        (ValueError, 13, "Type mismatch"),
    )

    def __init__(self):
        self.clear()

    def clear(self):
        self.number, self.source, self.description = 0, "", ""

    def set(self, error):
        if isinstance(error, VBError):
            self.number, self.source, self.description = error.number, error.source, error.description
            return
        self.source = ""
        for kind, number, description in self.KNOWN:
            if isinstance(error, kind):
                self.number, self.description = number, description
                return
        self.number, self.description = -1, str(error)

    def raise_(self, number, source=None, description=None):
        raise VBError(number, source, description)


err = _Err()


def round_(x, digits=0):
    """VBA の `Round` は偶数への丸め。Python の round と同じ / Banker's rounding."""
    return round(x, int(digits))


def fix(x):
    return int(x)


def sgn(x):
    return (x > 0) - (x < 0)


def sqr(x):
    return math.sqrt(x)


def string_(count, char):
    return text(char)[:1] * int(count)


def space(count):
    return " " * int(count)


def isempty(v):
    return v is None


def isnumeric(v):
    if v is None or isinstance(v, (bool, int, float)):
        return True
    try:
        return math.isfinite(float(str(v).replace(",", "")))
    except ValueError:
        return False


def iif(condition, yes, no):
    return yes if condition else no


def strreverse(s):
    return text(s)[::-1]


def ltrim(s):
    return text(s).lstrip(" ")


def rtrim(s):
    return text(s).rstrip(" ")


def instrrev(s, find, start=-1):
    s, find = text(s), text(find)
    end = len(s) if start == -1 else int(start)
    if end > len(s):
        return 0
    return s.rfind(find, 0, end) + 1 if find else end


def format_(value, pattern=None):
    """`Format` のうち数の書式 0 / 0.00 / #,##0 / #,##0.00 だけ。ほかは止まる / Only plain number patterns."""
    if pattern is None:
        return text(value)
    if isinstance(value, VBDate):
        return _format_date(value, pattern)
    m = re.fullmatch(r"(#,##)?0(\.0+)?", pattern)
    if not m:
        raise NotImplementedError(f"Format pattern: {pattern}")
    places = len(m.group(2) or ".") - 1
    # VBA は 5 を 0 から遠いほうへ丸める
    rounded = Decimal(repr(float(value))).quantize(Decimal(1).scaleb(-places), rounding=ROUND_HALF_UP)
    if rounded == 0:
        rounded = abs(rounded)
    return f"{rounded:{',' if m.group(1) else ''}.{places}f}"


class Collection:
    """VBA の `Collection`。番号は 1 から、キーは大文字小文字を区別しない / 1-based, case-insensitive keys."""

    def __init__(self):
        self._items = []  # (キー, 値)

    def _at(self, which):
        if isinstance(which, str):
            for i, (key, _) in enumerate(self._items):
                if key == which.lower():
                    return i
            raise VBError(5, None, "Invalid procedure call or argument")
        i = int(which)
        if not 1 <= i <= len(self._items):
            raise VBError(9, None, "Subscript out of range")
        return i - 1

    def add(self, value, key=None):
        if key is not None:
            key = key.lower()
            if any(k == key for k, _ in self._items):
                raise VBError(457, None, "This key is already associated with an element of this collection")
        self._items.append((key, value))

    def item(self, which):
        return self._items[self._at(which)][1]

    __call__ = item

    def remove(self, which):
        del self._items[self._at(which)]

    @property
    def count(self):
        return len(self._items)

    def __iter__(self):
        return iter([v for _, v in self._items])


class Dictionary:
    """`Scripting.Dictionary`。無いキーを読むと空の値で追加される(VBA と同じ)/ Reading a missing key adds it."""

    def __init__(self):
        self._data = {}

    def add(self, key, value):
        if key in self._data:
            raise VBError(457, None, "This key is already associated with an element of this collection")
        self._data[key] = value

    def __getitem__(self, key):
        return self._data.setdefault(key, None)

    def __setitem__(self, key, value):
        self._data[key] = value

    def exists(self, key):
        return key in self._data

    def remove(self, key):
        if key not in self._data:
            raise VBError(32811, None, "Element not found")
        del self._data[key]

    def removeall(self):
        self._data.clear()

    def keys(self):
        return list(self._data)

    def items(self):
        return list(self._data.values())

    @property
    def count(self):
        return len(self._data)

    def __iter__(self):
        return iter(list(self._data))


class VBDate(datetime):
    """VBA の日付。数を足すと日数ぶん進み、日付どうしの差は日数 / Numbers are days."""

    def __add__(self, other):
        if isinstance(other, (int, float)):
            other = timedelta(days=other)
        return _vbdate(datetime.__add__(self, other))

    __radd__ = __add__

    def __sub__(self, other):
        if isinstance(other, (int, float)):
            return self + (-other)
        if isinstance(other, datetime):
            return datetime.__sub__(self, other).total_seconds() / 86400
        return _vbdate(datetime.__sub__(self, other))


def _vbdate(d):
    return VBDate(d.year, d.month, d.day, d.hour, d.minute, d.second)


def now():
    return _vbdate(datetime.now())


def today():
    d = datetime.now()
    return VBDate(d.year, d.month, d.day)


def year(d):
    return d.year


def month(d):
    return d.month


def day(d):
    return d.day


def hour(d):
    return d.hour


def minute(d):
    return d.minute


def second(d):
    return d.second


def dateserial(y, m, d):
    """はみ出た月や日は繰り上げ・繰り下げる(VBA と同じ)/ Out-of-range months and days roll over."""
    y, m = int(y) + (int(m) - 1) // 12, (int(m) - 1) % 12 + 1
    return VBDate(y, m, 1) + (int(d) - 1)


def dateadd(interval, number, date):
    n, unit = int(number), interval.lower()
    if unit in ("yyyy", "m", "q"):
        months = date.month - 1 + n * {"yyyy": 12, "m": 1, "q": 3}[unit]
        y, m = date.year + months // 12, months % 12 + 1
        last = calendar.monthrange(y, m)[1]
        return _vbdate(date.replace(year=y, month=m, day=min(date.day, last)))
    steps = {"d": "days", "y": "days", "w": "days", "ww": "weeks", "h": "hours", "n": "minutes", "s": "seconds"}
    if unit not in steps:
        raise VBError(5, None, "Invalid procedure call or argument")
    return date + timedelta(**{steps[unit]: n})


def datediff(interval, first, second):
    """VBA と同じく、またいだ区切りの数を数える / Counts the boundaries crossed, as VBA does."""
    unit = interval.lower()
    if unit == "yyyy":
        return second.year - first.year
    if unit == "m":
        return (second.year - first.year) * 12 + second.month - first.month
    if unit == "q":
        return (second.year - first.year) * 4 + (second.month - 1) // 3 - (first.month - 1) // 3
    if unit in ("d", "y"):
        return second.toordinal() - first.toordinal()
    size = {"h": 3600, "n": 60, "s": 1}.get(unit)
    if size is None:
        raise VBError(5, None, "Invalid procedure call or argument")

    def ticks(d):
        return (d.toordinal() * 86400 + d.hour * 3600 + d.minute * 60 + d.second) // size

    return ticks(second) - ticks(first)


def _format_date(value, pattern):
    """yyyy mm dd hh nn ss と区切り / - : 空白だけ。`hh:` の直後の mm は分 / Only these tokens."""
    if not re.fullmatch(r"(?:yyyy|mm|dd|hh|nn|ss|[/\-: ])+", pattern, re.IGNORECASE):
        raise NotImplementedError(f"Format pattern: {pattern}")
    pattern = re.sub(r"(?i)(hh:)mm", lambda m: m.group(1) + "nn", pattern)
    parts = {"yyyy": f"{value.year:04}", "mm": f"{value.month:02}", "dd": f"{value.day:02}",
             "hh": f"{value.hour:02}", "nn": f"{value.minute:02}", "ss": f"{value.second:02}"}
    return re.sub(r"(?i)yyyy|mm|dd|hh|nn|ss", lambda m: parts[m.group(0).lower()], pattern)


def zones(*parts):
    """`Debug.Print a, b`: 14 桁ごとの区切り位置へ進む / Commas advance to the next 14-column zone."""
    line = ""
    for i, part in enumerate(parts):
        if i:
            line += " " * (14 - len(line) % 14)
        line += part
    return line


def span(start, stop, step=1):
    """`For i = start To stop Step step`(終わりを含む)。"""
    if step == 0:
        raise ValueError("Step 0")
    i = start
    while i <= stop if step > 0 else i >= stop:
        yield i
        i += step


def len_(s) -> int:
    return len(text(s))


def left(s, n) -> str:
    return text(s)[: int(n)]


def right(s, n) -> str:
    s = text(s)
    return s[max(len(s) - int(n), 0):]


def mid(s, start, length=None) -> str:
    s, i = text(s), int(start) - 1
    return s[i:] if length is None else s[i : i + int(length)]


def ucase(s) -> str:
    return text(s).upper()


def lcase(s) -> str:
    return text(s).lower()


def trim(s) -> str:
    return text(s).strip(" ")


def instr(s, part) -> int:
    return text(s).find(text(part)) + 1


def replace(s, old, new) -> str:
    return text(s).replace(text(old), text(new))


def cstr(v) -> str:
    return text(v)


def clng(v) -> int:
    return round(float(v))


def cdbl(v) -> float:
    return float(v)


def val(s) -> float:
    import re

    m = re.match(r"\s*[-+]?(\d+(\.\d*)?|\.\d+)", text(s))
    return float(m.group()) if m else 0.0


def int_(v) -> int:
    return math.floor(v)


def abs_(v):
    return abs(v)


def split(s, sep=" ") -> list:
    return text(s).split(sep)


def join(items, sep=" ") -> str:
    return sep.join(text(x) for x in items)


def ubound(a) -> int:
    return len(a) - 1


def lbound(a) -> int:
    return 0


def redim(old, upper, fill):
    """`ReDim (Preserve)`。old が空なら全部 fill。"""
    n = int(upper) + 1
    return list(old[:n]) + [fill] * (n - len(old[:n]))


def msgbox(message, *_):
    print(text(message))
    return 1


class Cell:
    def __init__(self, store, key):
        self._store, self._key = store, key

    @property
    def value(self):
        return self._store.get(self._key)

    @value.setter
    def value(self, v):
        self._store[self._key] = v


def _address(a: str) -> tuple:
    letters = "".join(c for c in a if c.isalpha()).upper()
    digits = "".join(c for c in a if c.isdigit())
    if not letters or not digits or ":" in a:
        raise NotImplementedError(f"Range({a!r}) is not supported (single cells only)")
    col = 0
    for c in letters:
        col = col * 26 + ord(c) - 64
    return int(digits), col


class Sheet:
    def __init__(self):
        self.data = {}

    def cells(self, row, col) -> Cell:
        return Cell(self.data, (int(row), int(col)))

    def range(self, address) -> Cell:
        return Cell(self.data, _address(address))


class Workbook(Sheet):
    """名前を指定しなければ最初の表(ActiveSheet に相当)。"""

    def __init__(self):
        super().__init__()
        self.sheets = {}

    def sheet(self, name) -> Sheet:
        return self.sheets.setdefault(name, Sheet())


class Recordset:
    def __init__(self, cursor):
        self.names = [d[0].lower() for d in cursor.description or []]
        self.rows, self.at = cursor.fetchall(), 0

    @property
    def eof(self) -> bool:
        return self.at >= len(self.rows)

    def field(self, name):
        return self.rows[self.at][self.names.index(name.lower())]

    def movenext(self):
        self.at += 1

    def close(self):
        pass


class Database:
    """Access の CurrentDb / DoCmd.RunSQL の代わり。VBART_DB でファイルを指定できる。"""

    def __init__(self):
        self._connection = None

    def _open(self):
        if self._connection is None:
            self._connection = sqlite3.connect(os.environ.get("VBART_DB", ":memory:"), isolation_level=None)
        return self._connection

    def execute(self, sql, *_):
        self._open().execute(sql)

    def openrecordset(self, sql, *_) -> Recordset:
        return Recordset(self._open().execute(sql))


xl = Workbook()
db = Database()
