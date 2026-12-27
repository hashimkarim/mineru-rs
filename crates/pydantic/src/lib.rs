//! pydantic 2 for the runtime in `crates/py`: models, validation of Python
//! values and JSON, the texts of errors, and serialization. The rules are
//! those of `pydantic` 2.14 and `pydantic_core` 2.50.

mod adapter;
pub mod dataclasses;
mod dump;
mod errors;
mod fields;
mod model;
mod numbers;
mod schema;
mod secret;
mod times;
mod url;
mod validate;

pub use adapter::TypeAdapter;
pub use errors::ValidationError;
pub use fields::{Field, PydanticUndefined};
pub use model::{BaseModel, computed_field, field_validator, model_serializer, model_validator};
pub use secret::SecretStr;
pub use url::{AnyHttpUrl, AnyUrl, HttpUrl};

use fields::limited;
use py::*;

/// `ConfigDict(...)`
#[allow(non_snake_case)]
pub fn ConfigDict(args: Args) -> R {
    construct(T::Dict, args)
}

native_module!("pydantic"; ConfigDict, Field, computed_field, field_validator, model_serializer, model_validator;
    AnyHttpUrl = AnyHttpUrl(),
    AnyUrl = AnyUrl(),
    BaseModel = BaseModel(),
    HttpUrl = HttpUrl(),
    JsonValue = typing::special("JsonValue"),
    NonNegativeFloat = limited(T::Float, "ge", Val::Int(0)),
    NonNegativeInt = limited(T::Int, "ge", Val::Int(0)),
    PositiveFloat = limited(T::Float, "gt", Val::Int(0)),
    PositiveInt = limited(T::Int, "gt", Val::Int(0)),
    SecretStr = SecretStr(),
    SerializationInfo = typing::special("SerializationInfo"),
    SerializerFunctionWrapHandler = typing::special("SerializerFunctionWrapHandler"),
    TypeAdapter = TypeAdapter(),
    ValidationError = ValidationError(),
);

pub mod core {
    pub use crate::dump::{to_json, to_jsonable_python};
    use crate::*;

    native_module!("pydantic_core"; to_json, to_jsonable_python;
        PydanticSerializationError = crate::dump::SerializationError(),
        PydanticUndefined = PydanticUndefined(),
        ValidationError = ValidationError(),
    );
}

/// Makes the modules known by name.
pub fn register() {
    os::register("pydantic", module);
    os::register("pydantic.dataclasses", dataclasses::module);
    os::register("pydantic_core", core::module);
}
