#![cfg_attr(rustfmt, rustfmt_skip)]
#![allow(dead_code)]
use const_struct_version::StructVersion;
#[serde(rename_all = "camelCase")]
struct User {
    #[serde(rename = "userId")]
    id: String,
    login_count: u32,
}
#[doc(hidden)]
const _: () = {
    extern crate const_struct_version as _const_struct_version;
    use _const_struct_version::__private::sha1::Digest as _;
    /// Automatically derived implementation of StructVersion
    #[automatically_derived]
    impl _const_struct_version::StructVersion for User {
        fn version() -> String {
            let mut hasher = _const_struct_version::__private::sha1::Sha1::new();
            _const_struct_version::__private::execute_if_serde_enabled(
                &mut hasher,
                |hasher| hasher.update("serde #[serde(rename_all = \"camelCase\")]"),
            );
            hasher.update("id");
            _const_struct_version::__private::execute_if_serde_enabled(
                &mut hasher,
                |hasher| hasher.update("serde #[serde(rename = \"userId\")]"),
            );
            hasher
                .update(
                    <String as _const_struct_version::StructVersion>::version()
                        .as_bytes(),
                );
            hasher.update("login_count");
            hasher
                .update(
                    <u32 as _const_struct_version::StructVersion>::version().as_bytes(),
                );
            ::alloc::__export::must_use({
                ::alloc::fmt::format(format_args!("{0:x}", hasher.finalize()))
            })
        }
    }
};
impl User {
    /// Returns a cached version of the structure's hash
    /// This is computed once and stored in a OnceLock for efficient access
    fn version_cached() -> &'static str {
        extern crate const_struct_version as _const_struct_version;
        static VERSION: ::std::sync::OnceLock<String> = ::std::sync::OnceLock::new();
        VERSION.get_or_init(|| <Self as _const_struct_version::StructVersion>::version())
    }
}
#[doc(hidden)]
#[allow(
    non_upper_case_globals,
    unused_attributes,
    unused_qualifications,
    clippy::absolute_paths,
)]
const _: () = {
    #[allow(unused_extern_crates, clippy::useless_attribute)]
    extern crate serde as _serde;
    #[automatically_derived]
    impl<'de> _serde::Deserialize<'de> for User {
        fn deserialize<__D>(
            __deserializer: __D,
        ) -> _serde::__private230::Result<Self, __D::Error>
        where
            __D: _serde::Deserializer<'de>,
        {
            #[allow(non_camel_case_types)]
            #[doc(hidden)]
            enum __Field {
                __field0,
                __field1,
                __ignore,
            }
            #[doc(hidden)]
            struct __FieldVisitor;
            #[automatically_derived]
            impl<'de> _serde::de::Visitor<'de> for __FieldVisitor {
                type Value = __Field;
                fn expecting(
                    &self,
                    __formatter: &mut _serde::__private230::Formatter,
                ) -> _serde::__private230::fmt::Result {
                    _serde::__private230::Formatter::write_str(
                        __formatter,
                        "field identifier",
                    )
                }
                fn visit_u64<__E>(
                    self,
                    __value: u64,
                ) -> _serde::__private230::Result<Self::Value, __E>
                where
                    __E: _serde::de::Error,
                {
                    match __value {
                        0u64 => _serde::__private230::Ok(__Field::__field0),
                        1u64 => _serde::__private230::Ok(__Field::__field1),
                        _ => _serde::__private230::Ok(__Field::__ignore),
                    }
                }
                fn visit_str<__E>(
                    self,
                    __value: &str,
                ) -> _serde::__private230::Result<Self::Value, __E>
                where
                    __E: _serde::de::Error,
                {
                    match __value {
                        "userId" => _serde::__private230::Ok(__Field::__field0),
                        "loginCount" => _serde::__private230::Ok(__Field::__field1),
                        _ => _serde::__private230::Ok(__Field::__ignore),
                    }
                }
                fn visit_bytes<__E>(
                    self,
                    __value: &[u8],
                ) -> _serde::__private230::Result<Self::Value, __E>
                where
                    __E: _serde::de::Error,
                {
                    match __value {
                        b"userId" => _serde::__private230::Ok(__Field::__field0),
                        b"loginCount" => _serde::__private230::Ok(__Field::__field1),
                        _ => _serde::__private230::Ok(__Field::__ignore),
                    }
                }
            }
            #[automatically_derived]
            impl<'de> _serde::Deserialize<'de> for __Field {
                #[inline]
                fn deserialize<__D>(
                    __deserializer: __D,
                ) -> _serde::__private230::Result<Self, __D::Error>
                where
                    __D: _serde::Deserializer<'de>,
                {
                    _serde::Deserializer::deserialize_identifier(
                        __deserializer,
                        __FieldVisitor,
                    )
                }
            }
            #[doc(hidden)]
            struct __Visitor<'de> {
                marker: _serde::__private230::PhantomData<User>,
                lifetime: _serde::__private230::PhantomData<&'de ()>,
            }
            #[automatically_derived]
            impl<'de> _serde::de::Visitor<'de> for __Visitor<'de> {
                type Value = User;
                fn expecting(
                    &self,
                    __formatter: &mut _serde::__private230::Formatter,
                ) -> _serde::__private230::fmt::Result {
                    _serde::__private230::Formatter::write_str(
                        __formatter,
                        "struct User",
                    )
                }
                #[inline]
                fn visit_seq<__A>(
                    self,
                    mut __seq: __A,
                ) -> _serde::__private230::Result<Self::Value, __A::Error>
                where
                    __A: _serde::de::SeqAccess<'de>,
                {
                    let __field0 = match _serde::de::SeqAccess::next_element::<
                        String,
                    >(&mut __seq)? {
                        _serde::__private230::Some(__value) => __value,
                        _serde::__private230::None => {
                            return _serde::__private230::Err(
                                _serde::de::Error::invalid_length(
                                    0usize,
                                    &"struct User with 2 elements",
                                ),
                            );
                        }
                    };
                    let __field1 = match _serde::de::SeqAccess::next_element::<
                        u32,
                    >(&mut __seq)? {
                        _serde::__private230::Some(__value) => __value,
                        _serde::__private230::None => {
                            return _serde::__private230::Err(
                                _serde::de::Error::invalid_length(
                                    1usize,
                                    &"struct User with 2 elements",
                                ),
                            );
                        }
                    };
                    _serde::__private230::Ok(User {
                        id: __field0,
                        login_count: __field1,
                    })
                }
                #[inline]
                fn visit_map<__A>(
                    self,
                    mut __map: __A,
                ) -> _serde::__private230::Result<Self::Value, __A::Error>
                where
                    __A: _serde::de::MapAccess<'de>,
                {
                    let mut __field0: _serde::__private230::Option<String> = _serde::__private230::None;
                    let mut __field1: _serde::__private230::Option<u32> = _serde::__private230::None;
                    while let _serde::__private230::Some(__key) = _serde::de::MapAccess::next_key::<
                        __Field,
                    >(&mut __map)? {
                        match __key {
                            __Field::__field0 => {
                                if _serde::__private230::Option::is_some(&__field0) {
                                    return _serde::__private230::Err(
                                        <__A::Error as _serde::de::Error>::duplicate_field("userId"),
                                    );
                                }
                                __field0 = _serde::__private230::Some(
                                    _serde::de::MapAccess::next_value::<String>(&mut __map)?,
                                );
                            }
                            __Field::__field1 => {
                                if _serde::__private230::Option::is_some(&__field1) {
                                    return _serde::__private230::Err(
                                        <__A::Error as _serde::de::Error>::duplicate_field(
                                            "loginCount",
                                        ),
                                    );
                                }
                                __field1 = _serde::__private230::Some(
                                    _serde::de::MapAccess::next_value::<u32>(&mut __map)?,
                                );
                            }
                            _ => {
                                let _ = _serde::de::MapAccess::next_value::<
                                    _serde::de::IgnoredAny,
                                >(&mut __map)?;
                            }
                        }
                    }
                    let __field0 = match __field0 {
                        _serde::__private230::Some(__field0) => __field0,
                        _serde::__private230::None => {
                            _serde::__private230::de::missing_field("userId")?
                        }
                    };
                    let __field1 = match __field1 {
                        _serde::__private230::Some(__field1) => __field1,
                        _serde::__private230::None => {
                            _serde::__private230::de::missing_field("loginCount")?
                        }
                    };
                    _serde::__private230::Ok(User {
                        id: __field0,
                        login_count: __field1,
                    })
                }
            }
            #[doc(hidden)]
            const FIELDS: &'static [&'static str] = &["userId", "loginCount"];
            _serde::Deserializer::deserialize_struct(
                __deserializer,
                "User",
                FIELDS,
                __Visitor {
                    marker: _serde::__private230::PhantomData::<User>,
                    lifetime: _serde::__private230::PhantomData,
                },
            )
        }
    }
};
struct User2 {
    #[serde(rename = "userId")]
    id: String,
    login_count: u32,
}
#[doc(hidden)]
const _: () = {
    extern crate const_struct_version as _const_struct_version;
    use _const_struct_version::__private::sha1::Digest as _;
    /// Automatically derived implementation of StructVersion
    #[automatically_derived]
    impl _const_struct_version::StructVersion for User2 {
        fn version() -> String {
            let mut hasher = _const_struct_version::__private::sha1::Sha1::new();
            hasher.update("id");
            _const_struct_version::__private::execute_if_serde_enabled(
                &mut hasher,
                |hasher| hasher.update("serde #[serde(rename = \"userId\")]"),
            );
            hasher
                .update(
                    <String as _const_struct_version::StructVersion>::version()
                        .as_bytes(),
                );
            hasher.update("login_count");
            hasher
                .update(
                    <u32 as _const_struct_version::StructVersion>::version().as_bytes(),
                );
            ::alloc::__export::must_use({
                ::alloc::fmt::format(format_args!("{0:x}", hasher.finalize()))
            })
        }
    }
};
impl User2 {
    /// Returns a cached version of the structure's hash
    /// This is computed once and stored in a OnceLock for efficient access
    fn version_cached() -> &'static str {
        extern crate const_struct_version as _const_struct_version;
        static VERSION: ::std::sync::OnceLock<String> = ::std::sync::OnceLock::new();
        VERSION.get_or_init(|| <Self as _const_struct_version::StructVersion>::version())
    }
}
#[doc(hidden)]
#[allow(
    non_upper_case_globals,
    unused_attributes,
    unused_qualifications,
    clippy::absolute_paths,
)]
const _: () = {
    #[allow(unused_extern_crates, clippy::useless_attribute)]
    extern crate serde as _serde;
    #[automatically_derived]
    impl<'de> _serde::Deserialize<'de> for User2 {
        fn deserialize<__D>(
            __deserializer: __D,
        ) -> _serde::__private230::Result<Self, __D::Error>
        where
            __D: _serde::Deserializer<'de>,
        {
            #[allow(non_camel_case_types)]
            #[doc(hidden)]
            enum __Field {
                __field0,
                __field1,
                __ignore,
            }
            #[doc(hidden)]
            struct __FieldVisitor;
            #[automatically_derived]
            impl<'de> _serde::de::Visitor<'de> for __FieldVisitor {
                type Value = __Field;
                fn expecting(
                    &self,
                    __formatter: &mut _serde::__private230::Formatter,
                ) -> _serde::__private230::fmt::Result {
                    _serde::__private230::Formatter::write_str(
                        __formatter,
                        "field identifier",
                    )
                }
                fn visit_u64<__E>(
                    self,
                    __value: u64,
                ) -> _serde::__private230::Result<Self::Value, __E>
                where
                    __E: _serde::de::Error,
                {
                    match __value {
                        0u64 => _serde::__private230::Ok(__Field::__field0),
                        1u64 => _serde::__private230::Ok(__Field::__field1),
                        _ => _serde::__private230::Ok(__Field::__ignore),
                    }
                }
                fn visit_str<__E>(
                    self,
                    __value: &str,
                ) -> _serde::__private230::Result<Self::Value, __E>
                where
                    __E: _serde::de::Error,
                {
                    match __value {
                        "userId" => _serde::__private230::Ok(__Field::__field0),
                        "login_count" => _serde::__private230::Ok(__Field::__field1),
                        _ => _serde::__private230::Ok(__Field::__ignore),
                    }
                }
                fn visit_bytes<__E>(
                    self,
                    __value: &[u8],
                ) -> _serde::__private230::Result<Self::Value, __E>
                where
                    __E: _serde::de::Error,
                {
                    match __value {
                        b"userId" => _serde::__private230::Ok(__Field::__field0),
                        b"login_count" => _serde::__private230::Ok(__Field::__field1),
                        _ => _serde::__private230::Ok(__Field::__ignore),
                    }
                }
            }
            #[automatically_derived]
            impl<'de> _serde::Deserialize<'de> for __Field {
                #[inline]
                fn deserialize<__D>(
                    __deserializer: __D,
                ) -> _serde::__private230::Result<Self, __D::Error>
                where
                    __D: _serde::Deserializer<'de>,
                {
                    _serde::Deserializer::deserialize_identifier(
                        __deserializer,
                        __FieldVisitor,
                    )
                }
            }
            #[doc(hidden)]
            struct __Visitor<'de> {
                marker: _serde::__private230::PhantomData<User2>,
                lifetime: _serde::__private230::PhantomData<&'de ()>,
            }
            #[automatically_derived]
            impl<'de> _serde::de::Visitor<'de> for __Visitor<'de> {
                type Value = User2;
                fn expecting(
                    &self,
                    __formatter: &mut _serde::__private230::Formatter,
                ) -> _serde::__private230::fmt::Result {
                    _serde::__private230::Formatter::write_str(
                        __formatter,
                        "struct User2",
                    )
                }
                #[inline]
                fn visit_seq<__A>(
                    self,
                    mut __seq: __A,
                ) -> _serde::__private230::Result<Self::Value, __A::Error>
                where
                    __A: _serde::de::SeqAccess<'de>,
                {
                    let __field0 = match _serde::de::SeqAccess::next_element::<
                        String,
                    >(&mut __seq)? {
                        _serde::__private230::Some(__value) => __value,
                        _serde::__private230::None => {
                            return _serde::__private230::Err(
                                _serde::de::Error::invalid_length(
                                    0usize,
                                    &"struct User2 with 2 elements",
                                ),
                            );
                        }
                    };
                    let __field1 = match _serde::de::SeqAccess::next_element::<
                        u32,
                    >(&mut __seq)? {
                        _serde::__private230::Some(__value) => __value,
                        _serde::__private230::None => {
                            return _serde::__private230::Err(
                                _serde::de::Error::invalid_length(
                                    1usize,
                                    &"struct User2 with 2 elements",
                                ),
                            );
                        }
                    };
                    _serde::__private230::Ok(User2 {
                        id: __field0,
                        login_count: __field1,
                    })
                }
                #[inline]
                fn visit_map<__A>(
                    self,
                    mut __map: __A,
                ) -> _serde::__private230::Result<Self::Value, __A::Error>
                where
                    __A: _serde::de::MapAccess<'de>,
                {
                    let mut __field0: _serde::__private230::Option<String> = _serde::__private230::None;
                    let mut __field1: _serde::__private230::Option<u32> = _serde::__private230::None;
                    while let _serde::__private230::Some(__key) = _serde::de::MapAccess::next_key::<
                        __Field,
                    >(&mut __map)? {
                        match __key {
                            __Field::__field0 => {
                                if _serde::__private230::Option::is_some(&__field0) {
                                    return _serde::__private230::Err(
                                        <__A::Error as _serde::de::Error>::duplicate_field("userId"),
                                    );
                                }
                                __field0 = _serde::__private230::Some(
                                    _serde::de::MapAccess::next_value::<String>(&mut __map)?,
                                );
                            }
                            __Field::__field1 => {
                                if _serde::__private230::Option::is_some(&__field1) {
                                    return _serde::__private230::Err(
                                        <__A::Error as _serde::de::Error>::duplicate_field(
                                            "login_count",
                                        ),
                                    );
                                }
                                __field1 = _serde::__private230::Some(
                                    _serde::de::MapAccess::next_value::<u32>(&mut __map)?,
                                );
                            }
                            _ => {
                                let _ = _serde::de::MapAccess::next_value::<
                                    _serde::de::IgnoredAny,
                                >(&mut __map)?;
                            }
                        }
                    }
                    let __field0 = match __field0 {
                        _serde::__private230::Some(__field0) => __field0,
                        _serde::__private230::None => {
                            _serde::__private230::de::missing_field("userId")?
                        }
                    };
                    let __field1 = match __field1 {
                        _serde::__private230::Some(__field1) => __field1,
                        _serde::__private230::None => {
                            _serde::__private230::de::missing_field("login_count")?
                        }
                    };
                    _serde::__private230::Ok(User2 {
                        id: __field0,
                        login_count: __field1,
                    })
                }
            }
            #[doc(hidden)]
            const FIELDS: &'static [&'static str] = &["userId", "login_count"];
            _serde::Deserializer::deserialize_struct(
                __deserializer,
                "User2",
                FIELDS,
                __Visitor {
                    marker: _serde::__private230::PhantomData::<User2>,
                    lifetime: _serde::__private230::PhantomData,
                },
            )
        }
    }
};
#[serde(rename_all = "camelCase")]
struct User3 {
    id: String,
    login_count: u32,
}
#[doc(hidden)]
const _: () = {
    extern crate const_struct_version as _const_struct_version;
    use _const_struct_version::__private::sha1::Digest as _;
    /// Automatically derived implementation of StructVersion
    #[automatically_derived]
    impl _const_struct_version::StructVersion for User3 {
        fn version() -> String {
            let mut hasher = _const_struct_version::__private::sha1::Sha1::new();
            _const_struct_version::__private::execute_if_serde_enabled(
                &mut hasher,
                |hasher| hasher.update("serde #[serde(rename_all = \"camelCase\")]"),
            );
            hasher.update("id");
            hasher
                .update(
                    <String as _const_struct_version::StructVersion>::version()
                        .as_bytes(),
                );
            hasher.update("login_count");
            hasher
                .update(
                    <u32 as _const_struct_version::StructVersion>::version().as_bytes(),
                );
            ::alloc::__export::must_use({
                ::alloc::fmt::format(format_args!("{0:x}", hasher.finalize()))
            })
        }
    }
};
impl User3 {
    /// Returns a cached version of the structure's hash
    /// This is computed once and stored in a OnceLock for efficient access
    fn version_cached() -> &'static str {
        extern crate const_struct_version as _const_struct_version;
        static VERSION: ::std::sync::OnceLock<String> = ::std::sync::OnceLock::new();
        VERSION.get_or_init(|| <Self as _const_struct_version::StructVersion>::version())
    }
}
#[doc(hidden)]
#[allow(
    non_upper_case_globals,
    unused_attributes,
    unused_qualifications,
    clippy::absolute_paths,
)]
const _: () = {
    #[allow(unused_extern_crates, clippy::useless_attribute)]
    extern crate serde as _serde;
    #[automatically_derived]
    impl<'de> _serde::Deserialize<'de> for User3 {
        fn deserialize<__D>(
            __deserializer: __D,
        ) -> _serde::__private230::Result<Self, __D::Error>
        where
            __D: _serde::Deserializer<'de>,
        {
            #[allow(non_camel_case_types)]
            #[doc(hidden)]
            enum __Field {
                __field0,
                __field1,
                __ignore,
            }
            #[doc(hidden)]
            struct __FieldVisitor;
            #[automatically_derived]
            impl<'de> _serde::de::Visitor<'de> for __FieldVisitor {
                type Value = __Field;
                fn expecting(
                    &self,
                    __formatter: &mut _serde::__private230::Formatter,
                ) -> _serde::__private230::fmt::Result {
                    _serde::__private230::Formatter::write_str(
                        __formatter,
                        "field identifier",
                    )
                }
                fn visit_u64<__E>(
                    self,
                    __value: u64,
                ) -> _serde::__private230::Result<Self::Value, __E>
                where
                    __E: _serde::de::Error,
                {
                    match __value {
                        0u64 => _serde::__private230::Ok(__Field::__field0),
                        1u64 => _serde::__private230::Ok(__Field::__field1),
                        _ => _serde::__private230::Ok(__Field::__ignore),
                    }
                }
                fn visit_str<__E>(
                    self,
                    __value: &str,
                ) -> _serde::__private230::Result<Self::Value, __E>
                where
                    __E: _serde::de::Error,
                {
                    match __value {
                        "id" => _serde::__private230::Ok(__Field::__field0),
                        "loginCount" => _serde::__private230::Ok(__Field::__field1),
                        _ => _serde::__private230::Ok(__Field::__ignore),
                    }
                }
                fn visit_bytes<__E>(
                    self,
                    __value: &[u8],
                ) -> _serde::__private230::Result<Self::Value, __E>
                where
                    __E: _serde::de::Error,
                {
                    match __value {
                        b"id" => _serde::__private230::Ok(__Field::__field0),
                        b"loginCount" => _serde::__private230::Ok(__Field::__field1),
                        _ => _serde::__private230::Ok(__Field::__ignore),
                    }
                }
            }
            #[automatically_derived]
            impl<'de> _serde::Deserialize<'de> for __Field {
                #[inline]
                fn deserialize<__D>(
                    __deserializer: __D,
                ) -> _serde::__private230::Result<Self, __D::Error>
                where
                    __D: _serde::Deserializer<'de>,
                {
                    _serde::Deserializer::deserialize_identifier(
                        __deserializer,
                        __FieldVisitor,
                    )
                }
            }
            #[doc(hidden)]
            struct __Visitor<'de> {
                marker: _serde::__private230::PhantomData<User3>,
                lifetime: _serde::__private230::PhantomData<&'de ()>,
            }
            #[automatically_derived]
            impl<'de> _serde::de::Visitor<'de> for __Visitor<'de> {
                type Value = User3;
                fn expecting(
                    &self,
                    __formatter: &mut _serde::__private230::Formatter,
                ) -> _serde::__private230::fmt::Result {
                    _serde::__private230::Formatter::write_str(
                        __formatter,
                        "struct User3",
                    )
                }
                #[inline]
                fn visit_seq<__A>(
                    self,
                    mut __seq: __A,
                ) -> _serde::__private230::Result<Self::Value, __A::Error>
                where
                    __A: _serde::de::SeqAccess<'de>,
                {
                    let __field0 = match _serde::de::SeqAccess::next_element::<
                        String,
                    >(&mut __seq)? {
                        _serde::__private230::Some(__value) => __value,
                        _serde::__private230::None => {
                            return _serde::__private230::Err(
                                _serde::de::Error::invalid_length(
                                    0usize,
                                    &"struct User3 with 2 elements",
                                ),
                            );
                        }
                    };
                    let __field1 = match _serde::de::SeqAccess::next_element::<
                        u32,
                    >(&mut __seq)? {
                        _serde::__private230::Some(__value) => __value,
                        _serde::__private230::None => {
                            return _serde::__private230::Err(
                                _serde::de::Error::invalid_length(
                                    1usize,
                                    &"struct User3 with 2 elements",
                                ),
                            );
                        }
                    };
                    _serde::__private230::Ok(User3 {
                        id: __field0,
                        login_count: __field1,
                    })
                }
                #[inline]
                fn visit_map<__A>(
                    self,
                    mut __map: __A,
                ) -> _serde::__private230::Result<Self::Value, __A::Error>
                where
                    __A: _serde::de::MapAccess<'de>,
                {
                    let mut __field0: _serde::__private230::Option<String> = _serde::__private230::None;
                    let mut __field1: _serde::__private230::Option<u32> = _serde::__private230::None;
                    while let _serde::__private230::Some(__key) = _serde::de::MapAccess::next_key::<
                        __Field,
                    >(&mut __map)? {
                        match __key {
                            __Field::__field0 => {
                                if _serde::__private230::Option::is_some(&__field0) {
                                    return _serde::__private230::Err(
                                        <__A::Error as _serde::de::Error>::duplicate_field("id"),
                                    );
                                }
                                __field0 = _serde::__private230::Some(
                                    _serde::de::MapAccess::next_value::<String>(&mut __map)?,
                                );
                            }
                            __Field::__field1 => {
                                if _serde::__private230::Option::is_some(&__field1) {
                                    return _serde::__private230::Err(
                                        <__A::Error as _serde::de::Error>::duplicate_field(
                                            "loginCount",
                                        ),
                                    );
                                }
                                __field1 = _serde::__private230::Some(
                                    _serde::de::MapAccess::next_value::<u32>(&mut __map)?,
                                );
                            }
                            _ => {
                                let _ = _serde::de::MapAccess::next_value::<
                                    _serde::de::IgnoredAny,
                                >(&mut __map)?;
                            }
                        }
                    }
                    let __field0 = match __field0 {
                        _serde::__private230::Some(__field0) => __field0,
                        _serde::__private230::None => {
                            _serde::__private230::de::missing_field("id")?
                        }
                    };
                    let __field1 = match __field1 {
                        _serde::__private230::Some(__field1) => __field1,
                        _serde::__private230::None => {
                            _serde::__private230::de::missing_field("loginCount")?
                        }
                    };
                    _serde::__private230::Ok(User3 {
                        id: __field0,
                        login_count: __field1,
                    })
                }
            }
            #[doc(hidden)]
            const FIELDS: &'static [&'static str] = &["id", "loginCount"];
            _serde::Deserializer::deserialize_struct(
                __deserializer,
                "User3",
                FIELDS,
                __Visitor {
                    marker: _serde::__private230::PhantomData::<User3>,
                    lifetime: _serde::__private230::PhantomData,
                },
            )
        }
    }
};
fn main() {
    let version = <User as StructVersion>::version();
    let version2 = <User2 as StructVersion>::version();
    let version3 = <User3 as StructVersion>::version();
    {
        match (&version, &version2) {
            (left_val, right_val) => {
                if *left_val == *right_val {
                    let kind = ::core::panicking::AssertKind::Ne;
                    ::core::panicking::assert_failed(
                        kind,
                        &*left_val,
                        &*right_val,
                        ::core::option::Option::None,
                    );
                }
            }
        }
    };
    {
        match (&version, &version3) {
            (left_val, right_val) => {
                if *left_val == *right_val {
                    let kind = ::core::panicking::AssertKind::Ne;
                    ::core::panicking::assert_failed(
                        kind,
                        &*left_val,
                        &*right_val,
                        ::core::option::Option::None,
                    );
                }
            }
        }
    };
    {
        match (&version2, &version3) {
            (left_val, right_val) => {
                if *left_val == *right_val {
                    let kind = ::core::panicking::AssertKind::Ne;
                    ::core::panicking::assert_failed(
                        kind,
                        &*left_val,
                        &*right_val,
                        ::core::option::Option::None,
                    );
                }
            }
        }
    };
}
extern crate test;
#[rustc_main]
#[coverage(off)]
#[doc(hidden)]
pub fn main() -> test::ExitCode {
    test::test_main_env_args(&[])
}
