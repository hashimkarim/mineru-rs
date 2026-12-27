"""pydantic: validation, errors, copies and serialization."""

from __future__ import annotations

import datetime
import json
import math
from copy import deepcopy
from enum import Enum
from pathlib import Path
from typing import Annotated, Any, ClassVar, Literal, Optional, TypeAlias, Union

from pydantic import (
    AnyHttpUrl,
    AnyUrl,
    BaseModel,
    ConfigDict,
    Field,
    JsonValue,
    NonNegativeInt,
    PositiveInt,
    SecretStr,
    SerializationInfo,
    SerializerFunctionWrapHandler,
    TypeAdapter,
    ValidationError,
    computed_field,
    field_validator,
    model_serializer,
    model_validator,
)
from pydantic.dataclasses import dataclass
from pydantic_core import to_json, to_jsonable_python


def attempt(label, f):
    try:
        v = f()
        print(label, type(v).__name__, repr(v))
    except ValidationError as e:
        print(label, "invalid", str(e))
        print("  ", e.error_count(), e.title, [(x["type"], x["loc"], x["msg"], x.get("ctx") and sorted(map(str, x["ctx"].items()))) for x in e.errors()])
    except Exception as e:
        print(label, type(e).__name__, e)


class Kind(str, Enum):
    TEXT = "text"
    LIST = "list"
    TABLE = "table"


class Plain(Enum):
    A = 1
    B = "b"


class Num(int, Enum):
    ONE = 1
    TWO = 2


VALUES = [
    None, True, False, 0, 1, -3, 7, 2**70, 0.0, 1.0, 2.5, -1e300, float("nan"), float("inf"), "", "a", "12", " 5 ", "1.5", "1e3", "true", "no", "text", "ünï", "1_000", "0x10", "+4", "nan", b"", b"ab", b"7", b"\xff",
    [], [1], ["1", 2], [1, "x"], (), (1, 2), (1, 2, 3), {"a": 1}, {1: 2}, {}, {1, 2}, frozenset([3]), range(2), Kind.TEXT, Plain.A, Num.TWO, Path("a/b"), object, 10**400,
]


class Bounds(BaseModel):
    a: int = Field(default=1, ge=0, le=10)
    b: float = Field(default=1, gt=0, lt=1.5, allow_inf_nan=False)
    c: str = Field(default="abc", min_length=2, max_length=4, pattern=r"^[a-z]+$")
    d: list[int] = Field(default_factory=list, min_length=1, max_length=2)
    e: int | None = Field(default=None, gt=0, strict=True)


class Strict(BaseModel):
    model_config = ConfigDict(extra="forbid", strict=True, validate_assignment=True)


class Span(Strict):
    type: Literal["text"]
    content: str = Field(min_length=1)
    styles: list[Literal["bold", "italic"]] = Field(default_factory=list)

    @field_validator("styles")
    @classmethod
    def _order(cls, value):
        if len(value) > 2:
            raise ValueError("too many styles")
        return sorted(set(value))


class Link(Strict):
    type: Literal["link"]
    url: str = Field(min_length=1)
    content: list[Span] = Field(min_length=1)

    @field_validator("url")
    @classmethod
    def _url(cls, value: str) -> str:
        if " " in value:
            raise ValueError("bad url")
        assert value != "x", "no x"
        return value.lower()


Inline: TypeAlias = Annotated[Union[Span, Link], Field(discriminator="type")]
INLINE = TypeAdapter(Inline)
INLINES = TypeAdapter(list[Inline])


class Block(Strict):
    type: Kind
    index: int | None = Field(default=None, ge=0)
    bbox: tuple[float, float] | None = None

    @field_validator("bbox", mode="before")
    @classmethod
    def _bbox(cls, value: Any):
        if value is None:
            return None
        if not isinstance(value, (list, tuple)) or len(value) != 2:
            raise ValueError("bbox must have two numbers")
        return tuple(float(v) for v in value)


class Text(Block):
    type: Literal[Kind.TEXT]
    content: list[Inline]
    note: str | None = Field(default=None, repr=False)


Child: TypeAlias = Annotated[Union[Text, "Tree"], Field(discriminator="type")]


class Tree(Block):
    _kinds: ClassVar[tuple[str, ...]] = (Kind.TEXT,)
    type: Literal[Kind.LIST, Kind.TABLE]
    content: list[Child]
    sub: Literal[Kind.TEXT, "raw"] | None = None
    merge: list[Literal[0, 1]] | None = None

    @property
    def first(self):
        return self.content[0]

    @model_validator(mode="after")
    def _check(self) -> Tree:
        if len(self.content) == 0:
            raise ValueError(f"{self.type} must not be empty")
        if self.index is not None and self.index > 100:
            raise ValueError("index too large")
        return self


Tree.model_rebuild()


class Document(Strict):
    model_config = ConfigDict(serialize_by_alias=True)

    extensions: dict[str, JsonValue] = Field(default_factory=dict)
    schema_version: Literal["2.0"] = "2.0"
    schema_id: str = Field(alias="schema")
    blocks: list[Child] = Field(default_factory=list)

    @model_serializer(mode="wrap")
    def _serialize(self, handler: SerializerFunctionWrapHandler, info: SerializationInfo):
        payload = handler(self)
        use_alias = info.by_alias is not False
        for name in ("schema_id", "schema_version", "extensions"):
            if info.exclude and name in info.exclude:
                continue
            if info.include is not None and name not in info.include:
                continue
            key = "schema" if name == "schema_id" and use_alias else name
            if key not in payload:
                payload[key] = deepcopy(getattr(self, name))
        return payload


class Special(Document):
    schema_id: Literal["special"] = Field(default="special", alias="schema")
    pages: list[list[dict[str, Any]]] = []


class Inner(BaseModel):
    left: str = "$"
    right: str = Field(default="$", min_length=1)


class Loose(BaseModel):
    """Everything that is not strict."""

    name: str
    count: int = 3
    ratio: float | None = None
    big: float | int | None = None
    enabled: Literal["auto"] | bool = "auto"
    inner: Inner = Field(default_factory=Inner)
    inners: list[Inner] = []
    table: dict[str, int] = {}
    kinds: dict[Kind, Num] = {}
    path: Optional[Path] = None
    token: SecretStr | None = Field(default=None, repr=False)
    hidden: Any = Field(default=None, exclude=True, repr=False)
    when: datetime.datetime | None = None
    names: tuple[str, ...] = ()
    one: Literal[1] = 1
    yes: Literal[True] = True
    pair: tuple[NonNegativeInt, PositiveInt] = (0, 1)
    data: bytes = b""
    kind: Kind = Kind.TEXT
    unique: set[str] = set()


class Allowed(BaseModel):
    model_config = ConfigDict(extra="allow", frozen=True)
    a: int = 1


class Named(BaseModel):
    model_config = {"hide_input_in_errors": True, "populate_by_name": True}
    first: int = Field(alias="firstName")
    second: str = Field(default="s", validation_alias="Second", serialization_alias="SECOND")


class Before(BaseModel):
    x: int
    y: int = 0

    @model_validator(mode="before")
    @classmethod
    def _old(cls, value: Any) -> Any:
        if isinstance(value, dict) and "stack" in value:
            raise ValueError("stack was removed")
        if isinstance(value, dict) and "xx" in value:
            return {**value, "x": value["xx"]}
        return value

    @computed_field
    @property
    def double(self) -> int:
        return self.x * 2


class Own(BaseModel):
    a: int

    def __init__(self, value, **rest):
        super().__init__(a=value, **rest)


@dataclass
class Region:
    top: Annotated[PositiveInt, Field(description="Top.")]
    size: Annotated[int, Field(ge=2)] = 2


@dataclass(frozen=True, slots=True)
class Image:
    anchor: tuple[int | None, int | None]
    data: str | None = None


def show(v):
    print("  dump", v.model_dump())
    print("  json", v.model_dump(mode="json"))
    print("  text", v.model_dump_json())
    print("  set", sorted(v.model_fields_set))


def run():
    adapters = {
        "int": int, "float": float, "str": str, "bool": bool, "bytes": bytes, "list[int]": list[int], "dict": dict[str, int], "tuple": tuple[int, ...], "pair": tuple[int, str], "set": set[int], "opt": int | None,
        "float|int": float | int | None, "auto": Literal["auto", 1] | bool, "kind": Kind, "plain": Plain, "num": Num, "literal": Literal[Kind.TEXT, "raw", 2, None], "json": JsonValue, "path": Path, "any": Any, "secret": SecretStr,
        "union": int | str | list[int], "pos": PositiveInt, "str|int": str | int, "frozen": frozenset[str], "listany": list, "url": AnyUrl, "http": AnyHttpUrl, "when": datetime.datetime,
    }
    for name, t in adapters.items():
        a = TypeAdapter(t)
        for v in VALUES:
            attempt(f"{name} {v!r:.40}", lambda: a.validate_python(v))
            if name in ("int", "float", "str", "bool", "list[int]", "tuple", "opt", "kind", "literal", "union", "dict", "json", "float|int"):
                attempt(f"{name} strict {v!r:.40}", lambda: a.validate_python(v, strict=True))
        for s in ("1", "1.0", "1.5", '"1"', '"text"', "null", "true", "[1, 2]", '["1"]', '{"a": 1}', "nan", "[1", "", '{"a": 1, "a": 2}', "1e400", "12345678901234567890123"):
            if name in ("url", "http", "when"):
                continue
            attempt(f"{name} json {s}", lambda: a.validate_json(s))
    for s in ("2024-01-02", "2024-01-02T03:04:05", "2024-01-02T03:04:05Z", "2024-01-02 03:04:05.25+02:00", 0, 1700000000, 1700000000.5, "x", "2024-13-01"):
        attempt(f"when {s}", lambda: TypeAdapter(datetime.datetime).validate_python(s))
    for s in ("http://a.b", "HTTPS://User:pw@Example.COM:443/a/../b?q=1 2#f", "http://", "ftp://x/y", "a.b", "mailto:x@y.z", "http://[::1]:80/", "https://bücher.de/ü", "file:///etc/x", "http://a b"):
        attempt(f"any url {s}", lambda: str(TypeAdapter(AnyUrl).validate_python(s)))
        attempt(f"http url {s}", lambda: str(AnyHttpUrl(s)))

    for kw in ({}, {"a": 11}, {"a": -1, "b": 0}, {"b": math.inf}, {"b": 1.5}, {"c": "a"}, {"c": "abcde"}, {"c": "ab1"}, {"d": []}, {"d": [1, 2, 3]}, {"e": "4"}, {"e": 0}, {"e": 5, "zz": 1}, {"a": "3", "b": "0.5"}):
        attempt(f"bounds {kw}", lambda: Bounds(**kw))

    good = {"type": "text", "content": "hi", "styles": ["italic", "bold"]}
    link = {"type": "link", "url": "HTTP://A", "content": [good]}
    for v in (good, link, {}, [], None, {"type": "other"}, {"type": Kind.TEXT, "content": "x"}, {**good, "content": ""}, {**good, "extra": 1}, {**good, "styles": ("bold",)}, {**good, "styles": ["odd", 1]}, {**good, "styles": ["bold"] * 3}, {**link, "content": []}, {**link, "url": "a b"}, {**link, "url": "x"}, {"content": "a"}, {"type": "text"}, Span(**good), Link(**link), {**link, "content": [Span(**good), {"type": "text"}]}, {**good, "content": 5}):
        attempt(f"inline {v!r:.60}", lambda: INLINE.validate_python(v))
        attempt(f"inlines {v!r:.60}", lambda: INLINES.validate_python([v]))

    text = {"type": "text", "content": [good, link], "bbox": [0, 1]}
    tree = {"type": "list", "index": 4, "content": [text, {"type": "table", "content": [text], "sub": "raw", "merge": [0, 1]}]}
    for v in (text, tree, {**tree, "content": []}, {**tree, "index": 101}, {**tree, "index": -1}, {**tree, "sub": "list"}, {**tree, "sub": Kind.TEXT}, {**tree, "merge": [True, 2]}, {**text, "bbox": [1]}, {**text, "bbox": 5}, {**tree, "content": [{"type": "list", "content": []}]}, {"type": "table"}, {**text, "note": "secret"}):
        attempt(f"child {v!r:.60}", lambda: TypeAdapter(Child).validate_python(v))
    t = Tree.model_validate(tree)
    show(t)
    print(t.type is Kind.LIST, t.first.type is Kind.TEXT, t._kinds, t.content[1].sub, type(t.content[1].type))
    print(t.model_dump(exclude_defaults=True), t.model_dump(exclude_unset=True), t.model_dump(exclude_none=True, mode="json"))
    print(t.model_dump(include={"type", "index"}), t.model_dump(exclude={"content"}), t.model_dump(exclude={"content": {0: True}}), t.model_dump(include={"content": {"__all__": {"type"}}}))
    c = t.model_copy(update={"index": 9})
    d = t.model_copy(deep=True)
    print(c.index, c.content is t.content, d.content is t.content, d == t, c == t, sorted(c.model_fields_set), c.model_fields_set is t.model_fields_set)
    e = deepcopy(t)
    e.content[0].note = "changed"
    print(e == t, t.content[0].note, sorted(e.content[0].model_fields_set))

    def assign(name, value):
        x = Tree.model_validate(tree)
        setattr(x, name, value)
        return x

    for n, v in (("index", 7), ("index", -1), ("index", 200), ("index", "7"), ("type", "list"), ("type", "text"), ("content", []), ("bbox", [1, 2]), ("nope", 1), ("first", 1), ("sub", "raw")):
        attempt(f"assign {n} {v!r}", lambda: assign(n, v))
    attempt("get", lambda: t.nope)
    attempt("class get", lambda: Tree.index)

    for v in ({"schema": "a"}, {"schema_id": "a"}, {"schema": "a", "extensions": {"x": [1, {"y": None}]}}, {"schema": "a", "extensions": {"x": {1: 2}}}, {"schema": "a", "extensions": {"x": (1,)}}, {"schema": "a", "schema_version": "3"}, {"schema": 3}, {}, {"schema": "a", "blocks": [tree]}):
        attempt(f"document {v!r:.60}", lambda: Document.model_validate(v))
        attempt(f"special {v!r:.60}", lambda: Special.model_validate(v))
    doc = Document.model_validate({"schema": "a", "extensions": {"k": 1}, "blocks": [text]})
    show(doc)
    for kw in ({"exclude_defaults": True}, {"by_alias": False}, {"by_alias": True}, {"exclude": {"extensions"}}, {"include": {"blocks"}}, {"exclude_defaults": True, "mode": "json"}, {"exclude_unset": True}):
        print("  ", kw, doc.model_dump(**kw))
        print("  ", kw, Special(pages=[[{"a": 1}]]).model_dump(**kw))
    for m in (Document, Special, Tree, Bounds, Loose, Named):
        print(m.__name__, {k: (f.annotation if isinstance(f.annotation, type) else 0, f.default, f.alias, f.is_required(), f.description) for k, f in m.model_fields.items() if k not in ("bbox", "kind", "kinds")})
    print(Special.model_fields["schema_id"].default, repr(Bounds.model_fields["a"].default_factory))

    for kw in ({}, {"name": "n"}, {"name": 1}, {"name": Kind.TEXT, "count": "4", "ratio": "0.5", "enabled": True}, {"name": "n", "enabled": "auto", "big": 3}, {"name": "n", "enabled": "on", "big": 3.0}, {"name": "n", "enabled": "maybe"}, {"name": "n", "inner": {"left": "("}, "inners": [{}, Inner(right=")")]},
               {"name": "n", "inner": {"right": ""}}, {"name": "n", "inner": 5}, {"name": "n", "table": {"a": "1", "b": 2.0}}, {"name": "n", "table": {"a": "x", 1: 2}}, {"name": "n", "kinds": {"text": 1, "list": "2"}}, {"name": "n", "kinds": {"none": 1}}, {"name": "n", "path": "a//b", "token": "pw", "hidden": 5, "when": "2024-01-02"},
               {"name": "n", "names": ["a", "b"], "one": 1, "pair": [0, 0]}, {"name": "n", "one": 2, "yes": False}, {"name": "n", "one": True, "yes": 1}, {"name": "n", "data": "x", "kind": "table", "unique": ["a", "a"]}, {"name": "n", "kind": "zz", "ratio": "z"}):
        attempt(f"loose {kw}", lambda: Loose(**kw))
    big = Loose(name="n", ratio=1e22, big=5, token="pw", hidden=3, when="2024-01-02T03:04:05Z", path="a", data=b"x", unique=["a"], names=["x"], kinds={"text": 1}, inners=[{"left": "é\n\"</"}])
    show(big)
    print(big, str(big.token), repr(big.token), big.token.get_secret_value(), len(big.token), big.token == SecretStr("pw"))
    print(big.model_dump_json(indent=2, exclude={"when"}))
    print(big.model_dump_json(exclude_defaults=True), big.model_dump_json(include={"name", "ratio"}))
    print([k for k, v in big], dict(Inner()), Inner() == Inner(), Inner() == Inner(left="x"), Inner() != Inner(), Inner() == 5)
    attempt("hash", lambda: hash(Inner()))
    big.count = "free"
    big.inner.left = 5
    print(big.count, big.inner, sorted(big.inner.model_fields_set))

    a = Allowed(a="2", b=[1], c="x")
    print(a, a.b, a.model_extra, a.model_dump(), sorted(a.model_fields_set), a == Allowed(a=2, b=[1], c="x"))
    attempt("frozen", lambda: setattr(a, "a", 3))
    print(hash(Allowed(a=1)) == hash(Allowed(a=1)))
    for kw in ({"firstName": 1}, {"first": 2, "Second": "t"}, {"first": "x"}, {"firstName": 1, "second": "u"}):
        attempt(f"named {kw}", lambda: Named(**kw))
    n = Named(firstName=1)
    print(n.model_dump(), n.model_dump(by_alias=True), n.model_dump_json(by_alias=True))
    for v in ({"x": 1}, {"xx": 2}, {"stack": 1}, Before(x=5), 5, {"x": 1, "y": None}):
        attempt(f"before {v!r}", lambda: Before.model_validate(v))
    show(Before(x=4))
    attempt("own", lambda: Own(4))
    attempt("own", lambda: Own("z"))
    attempt("positional", lambda: Inner("a"))
    attempt("json", lambda: Loose.model_validate_json('{"name": "é", "names": ["a"], "table": {"a": 1.0}, "when": "2024-01-02T00:00:00", "path": "x", "data": "yz", "pair": [1, 2]}'))
    attempt("json", lambda: Tree.model_validate_json(json.dumps(tree)))
    attempt("json", lambda: Tree.model_validate_json('{"type": "list", "content": 5, "index": 1.0}'))
    attempt("json", lambda: Tree.model_validate_json('{"type": '))
    attempt("json", lambda: Tree.model_validate_json("[1]"))
    attempt("strict", lambda: Inner.model_validate({"left": 5}, strict=True))
    attempt("construct", lambda: Inner.model_construct(left=5, other=2))

    for v in ((1, 2), (0, 1), ("3", 4)):
        attempt(f"region {v}", lambda: Region(*v))
    attempt("region", lambda: Region(top=2))
    attempt("region", lambda: Region())
    attempt("image", lambda: Image((1, None)))
    attempt("image", lambda: Image(anchor=[1, "2"], data="x"))
    attempt("image", lambda: Image((1,)))
    attempt("image eq", lambda: Image((1, None)) == Image((1, None)))
    attempt("json value", lambda: to_jsonable_python({"a": [Inner(), Kind.TEXT, Path("x"), (1, 2), {3}], 1: b"x", "t": datetime.datetime(2024, 1, 2), "f": 1.0, "n": None, "i": math.inf}))
    attempt("json text", lambda: to_json({"a": [Inner(), Kind.TEXT, 1e22, 1e-7, 0.1, 1.0, math.nan, 2**70], "é": "\x7f\x1f\u2028"}))
    attempt("json text", lambda: to_json([1, {}, [], {"a": []}], indent=2))
    attempt("json text", lambda: to_json(object()))
