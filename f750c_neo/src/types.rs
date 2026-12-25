use strum::{AsRefStr, EnumString};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Type {
    Builtin(BuiltinType),
    /// User-defined types denoted by a fully qualified name.
    UserDefined(String),
    Void,
    Array(Box<Type>, usize),
    DynamicArray(Box<Type>),
    Ptr(Box<Type>),
    Maybe(Box<Type>),
}

impl Type {
    pub fn get_base_type(&self) -> &Type {
        match self {
            Type::Void => self,
            Type::Builtin(_) => self,
            Type::UserDefined(_) => self,
            Type::Array(base, _) => base.get_base_type(),
            Type::DynamicArray(base) => base.get_base_type(),
            Type::Ptr(base) => base.get_base_type(),
            Type::Maybe(base) => base.get_base_type(),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, AsRefStr, EnumString)]
pub enum BuiltinType {
    #[strum(serialize = "b")]
    Byte,
    #[strum(serialize = "w")]
    Word,
    #[strum(serialize = "dw")]
    Dword,
    #[strum(serialize = "qw")]
    Qword,
    #[strum(serialize = "sb")]
    SignedByte,
    #[strum(serialize = "sw")]
    SignedWord,
    #[strum(serialize = "sdw")]
    SignedDword,
    #[strum(serialize = "sqw")]
    SignedQword,
    #[strum(serialize = "f")]
    Float,
    #[strum(serialize = "df")]
    Double,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum BuiltinTypeValue {
    Byte(u8),
    Word(u16),
    Dword(u32),
    Qword(u64),
    SignedByte(i8),
    SignedWord(i16),
    SignedDword(i32),
    SignedQword(i64),
    Float(f32),
    Double(f64),
}

impl BuiltinTypeValue {
    pub fn get_type(&self) -> BuiltinType {
        match self {
            BuiltinTypeValue::Byte(_) => BuiltinType::Byte,
            BuiltinTypeValue::Word(_) => BuiltinType::Word,
            BuiltinTypeValue::Dword(_) => BuiltinType::Dword,
            BuiltinTypeValue::Qword(_) => BuiltinType::Qword,
            BuiltinTypeValue::SignedByte(_) => BuiltinType::SignedByte,
            BuiltinTypeValue::SignedWord(_) => BuiltinType::SignedWord,
            BuiltinTypeValue::SignedDword(_) => BuiltinType::SignedDword,
            BuiltinTypeValue::SignedQword(_) => BuiltinType::SignedQword,
            BuiltinTypeValue::Float(_) => BuiltinType::Float,
            BuiltinTypeValue::Double(_) => BuiltinType::Double,
        }
    }
}

impl From<BuiltinTypeValue> for BuiltinType {
    fn from(value: BuiltinTypeValue) -> Self {
        value.get_type()
    }
}