//! Words that stand in the database and in answers.

/// An enum of words, which is written and read as such.
macro_rules! names {
    ($($(#[$note:meta])* $kind:ident { $($(#[$about:meta])* $item:ident = $name:literal),* $(,)? })*) => {$(
        $(#[$note])*
        #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
        pub enum $kind { $($(#[$about])* $item),* }

        impl $kind {
            pub const ALL: &[Self] = &[$(Self::$item),*];

            pub fn name(self) -> &'static str {
                match self { $(Self::$item => $name),* }
            }

            pub fn named(name: &str) -> Option<Self> {
                Self::ALL.iter().copied().find(|item| item.name() == name)
            }
        }

        impl serde::Serialize for $kind {
            fn serialize<S: serde::Serializer>(&self, to: S) -> Result<S::Ok, S::Error> {
                to.serialize_str(self.name())
            }
        }

        impl<'de> serde::Deserialize<'de> for $kind {
            fn deserialize<D: serde::Deserializer<'de>>(from: D) -> Result<Self, D::Error> {
                let name = <std::borrow::Cow<str>>::deserialize(from)?;
                Self::named(&name).ok_or_else(|| serde::de::Error::custom(format!("unknown word {name:?}")))
            }
        }

        impl rusqlite::ToSql for $kind {
            fn to_sql(&self) -> rusqlite::Result<rusqlite::types::ToSqlOutput<'_>> {
                self.name().to_sql()
            }
        }

        impl rusqlite::types::FromSql for $kind {
            fn column_result(value: rusqlite::types::ValueRef) -> rusqlite::types::FromSqlResult<Self> {
                Self::named(value.as_str()?).ok_or(rusqlite::types::FromSqlError::InvalidType)
            }
        }
    )*};
}

names! {
    FileStatus { Active = "active", Deleted = "deleted", Unreachable = "unreachable" }

    ParseStatus {
        Pending = "pending",
        Done = "done",
        Parsing = "parsing",
        Failed = "failed",
        /// Its result is no longer valid.
        Superseded = "superseded",
    }

    ScanStatus { Pending = "pending", Running = "running", Done = "done", Failed = "failed" }

    ScanKind { Manual = "manual", Watch = "watch" }

    ScanSource {
        Unknown = "unknown",
        Cli = "cli",
        Sdk = "sdk",
        Api = "api",
        Watch = "watch",
        System = "system",
    }

    WatchStatus { Active = "active", Unreachable = "unreachable" }

    PictureFormat { Jpeg = "jpeg", Png = "png", Webp = "webp" }

    /// Where a parse server is.
    Local { Disabled = "disabled", Managed = "managed", SelfHosted = "self_hosted" }

    /// Where the value of a setting is from.
    Source { Default = "default", Override = "override", Environment = "environment" }
}
