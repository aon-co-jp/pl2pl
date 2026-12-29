"""Blade の共通関数(trans・url など)の代わり。認可とログインは「安全側=無し」を返す。"""
import os

from jinja2 import pass_context
from markupsafe import Markup

from lang_en import LANG


def trans(key, replace=None, *_):
    text = LANG.get(key, key)
    for name, value in (replace or {}).items():
        for n, v in ((name, str(value)), (name.upper(), str(value).upper()), (name.capitalize(), str(value).capitalize())):
            text = text.replace(":" + n, v)
    return text


def trans_choice(key, count, replace=None, *_):
    number = len(count) if hasattr(count, "__len__") else count
    parts = trans(key, {**(replace or {}), "count": number}).split("|")
    picked = parts[0] if number == 1 or len(parts) == 1 else parts[-1]
    if picked.startswith(("{", "[")):
        picked = picked.split(" ", 1)[-1]
    return picked


def url(path="", *_):
    path = str(path)
    return path if "://" in path else "/" + path.lstrip("/")


class _Guest:
    def isGuest(self):
        return True

    def can(self, *_):
        return False

    def check(self):
        return False

    def guest(self):
        return True

    def user(self):
        return self


class _Session(dict):
    def has(self, key):
        return key in self


class _Errors:
    """Laravel の `$errors` の代わり(検証エラーが無い状態)。"""

    def has(self, *_):
        return False

    def any(self):
        return False

    def first(self, *_):
        return ""

    def all(self):
        return []

    def get(self, *_):
        return []


@pass_context
def userCan(context, ability, *_):
    request = context.get("request")
    return str(ability) in getattr(getattr(request, "state", None), "abilities", [])


def session(key=None, default=None):
    return _Session() if key is None else default


class _Settings:
    def get(self, key=None, default=None):
        return default

    def getForCurrentUser(self, key=None, default=None):
        return default


def setting(key=None, default=None):
    return _Settings() if key is None else default


def blade_class(items):
    """`@class([...])`: 番号キーは常に、名前キーは値が真のとき出す。"""
    names = [v if isinstance(k, int) else k for k, v in _items(items) if isinstance(k, int) or v]
    return Markup('class="{}"').format(" ".join(map(str, names)))


def blade_style(items):
    rules = [str(v if isinstance(k, int) else k).rstrip(";") for k, v in _items(items) if isinstance(k, int) or v]
    return Markup('style="{}"').format(" ".join(r + ";" for r in rules))


def _items(items):
    if isinstance(items, dict):
        return items.items()
    return enumerate([items] if isinstance(items, str) else items)


def app_env(*names):
    flat = []
    for name in names:
        flat.extend(name.values() if isinstance(name, dict) else name if isinstance(name, list) else [name])
    return os.environ.get("APP_ENV", "production") in flat


def method_field(method):
    return Markup('<input type="hidden" name="_method" value="{}">').format(method)


GLOBALS = {
    "blade_class": blade_class,
    "blade_style": blade_style,
    "app_env": app_env,
    "errors": _Errors(),
    "trans": trans,
    "__": trans,
    "trans_choice": trans_choice,
    "url": url,
    "userCan": userCan,
    "user": _Guest,
    "auth": _Guest,
    "session": session,
    "csrf_field": lambda: "",
    "method_field": method_field,
    "old": lambda name=None, default="": default,
    "setting": setting,
    "config": lambda key=None, default=None: default,
    "is_null": lambda value: value is None,
    "in_array": lambda needle, haystack, *_: needle in (haystack or []),
    "intval": lambda value: int(value or 0),
    "str_replace": lambda search, replace, subject: str(subject).replace(str(search), str(replace)),
}


def install(env):
    env.add_extension("jinja2.ext.loopcontrols")
    env.globals.update(GLOBALS)
