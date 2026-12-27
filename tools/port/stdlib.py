"""Modules of CPython 3.12 that are written in Python: `python tools/pyrs tools/port/stdlib.py`."""

import pathlib
import sysconfig

LIB = pathlib.Path(sysconfig.get_paths()["stdlib"])
CRATE = "pystd"
LIBRARIES = {CRATE}


def module(name, file=None, only=None):
    path = LIB / (file or name.replace(".", "/") + ".py")
    return (name, path if path.exists() else LIB / name, CRATE, only)


# `decimal` and `datetime` have C versions; these are the reference ones.
PACKAGES = [
    module("genericpath"), module("posixpath"), module("ntpath"), module("fnmatch"), module("glob"), module("pathlib"), module("shutil"), module("tempfile"),
    module("html", "html"), module("_markupbase"), module("urllib.parse"), module("urllib", "urllib/__init__.py"),
    module("difflib"), module("fractions"), module("numbers"), module("decimal", "_pydecimal.py"), module("datetime", "_pydatetime.py"),
    module("ipaddress"), module("uuid"), module("zipfile", "zipfile", lambda n: "_path" not in n), module("mimetypes"), module("textwrap"), module("string"), module("csv"), module("colorsys"),
    module("email", "email"), module("quopri"), module("xml.etree.ElementTree"), module("xml.etree", "xml/etree/__init__.py"), module("xml", "xml/__init__.py"),
    module("xml.etree.ElementPath"), module("queue"),
]
TARGETS = {CRATE: "crates/pystd"}

ISO = "raise ValueError(f'Invalid isoformat string: {%s!r}')"
# The reference uses the C versions of these two, whose messages differ.
EDITS = {
    "decimal": [
        ("raise error(explanation)", "raise error([condition])"),
        ("Cannot convert NaN to integer", "cannot convert NaN to integer"),
        ("Cannot convert infinity to integer", "cannot convert Infinity to integer"),
    ],
    "datetime": [
        ("raise ValueError('year must be in %d..%d' % (MINYEAR, MAXYEAR), year)", "raise ValueError('year %i is out of range' % year)"),
        ("'month must be in 1..12', month", "'month must be in 1..12'"),
        ("raise ValueError('day must be in 1..%d' % dim, day)", "raise ValueError('day is out of range for month')"),
        ("'hour must be in 0..23', hour", "'hour must be in 0..23'"),
        ("'minute must be in 0..59', minute", "'minute must be in 0..59'"),
        ("'second must be in 0..59', second", "'second must be in 0..59'"),
        ("'microsecond must be in 0..999999', microsecond", "'microsecond must be in 0..999999'"),
        ("'fold must be either 0 or 1', fold", "'fold must be either 0 or 1'"),
        ("            return cls(*_parse_isoformat_date(date_string))\n        except Exception:\n            " + ISO % "date_string", "            fields = _parse_isoformat_date(date_string)\n        except Exception:\n            " + ISO % "date_string" + "\n        return cls(*fields)"),
        ("            return cls(*_parse_isoformat_time(time_string))\n        except Exception:\n            " + ISO % "time_string", "            fields = _parse_isoformat_time(time_string)\n        except Exception:\n            " + ISO % "time_string" + "\n        return cls(*fields)"),
        ("(f'{self.__class__.__name__}'", "(f'datetime.{self.__class__.__name__}'"),
    ],
}
