use strum::{AsRefStr, EnumString};

pub type FullyQualifiedName = String;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Type {
    Primitive(PrimitiveType),
    /// User-defined types denoted by a fully qualified name.
    UserDefined(FullyQualifiedName),
    
    Array(Box<Type>, usize),
    Slice(Box<Type>),
    Ptr(Box<Type>),
    Maybe(Box<Type>),
}

impl Type {
    pub fn get_base_type(&self) -> &Type {
        match self {
            Type::Primitive(_) => self,
            Type::UserDefined(_) => self,
            Type::Array(base, _) => base.get_base_type(),
            Type::Slice(base) => base.get_base_type(),
            Type::Ptr(base) => base.get_base_type(),
            Type::Maybe(base) => base.get_base_type(),
        }
    }

    pub fn is_logically_valid(&self) -> bool {
        match self {
            _ => true,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, AsRefStr, EnumString)]
pub enum PrimitiveType {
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
    #[strum(serialize = "char")]
    Char,
    #[strum(serialize = "str")]
    StringSlice,
    #[strum(serialize = "string")]
    String,
    #[strum(serialize = "void")]
    Void,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum PrimitiveValue {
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

impl PrimitiveValue {
    pub fn get_type(&self) -> PrimitiveType {
        match self {
            PrimitiveValue::Byte(_) => PrimitiveType::Byte,
            PrimitiveValue::Word(_) => PrimitiveType::Word,
            PrimitiveValue::Dword(_) => PrimitiveType::Dword,
            PrimitiveValue::Qword(_) => PrimitiveType::Qword,
            PrimitiveValue::SignedByte(_) => PrimitiveType::SignedByte,
            PrimitiveValue::SignedWord(_) => PrimitiveType::SignedWord,
            PrimitiveValue::SignedDword(_) => PrimitiveType::SignedDword,
            PrimitiveValue::SignedQword(_) => PrimitiveType::SignedQword,
            PrimitiveValue::Float(_) => PrimitiveType::Float,
            PrimitiveValue::Double(_) => PrimitiveType::Double,
        }
    }
}

impl From<PrimitiveValue> for PrimitiveType {
    fn from(value: PrimitiveValue) -> Self {
        value.get_type()
    }
}