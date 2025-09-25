use serde::{Deserialize, Serialize};

use std::collections::HashMap;

#[derive(Serialize, Deserialize, Debug, PartialEq, Clone)]
pub enum Pod {
    Null,
    String(String),
    Integer(i64),
    Float(f64),
    Boolean(bool),
    Array(Vec<Pod>),
    Hash(HashMap<String, Pod>),
}

impl Pod {
    #[must_use] pub fn nested_get(&self, key: &str) -> Option<&Self> {
        let mut current = self;
        for subkey in key.split('.') {
            match current {
                Self::Hash(hash) => match hash.get(subkey) {
                    Some(pod) => current = pod,
                    None => return None,
                },
                _ => return None,
            }
        }
        Some(current)
    }

    #[must_use] pub fn new_hash() -> Self {
        Self::Hash(HashMap::new())
    }

    #[must_use] pub const fn new_array() -> Self {
        Self::Array(Vec::new())
    }

    pub fn insert<T>(&mut self, key: String, value: T) -> Result<(), String>
    where
        T: Into<Self>,
    {
        if let Self::Hash(hash) = self {
            hash.insert(key, value.into());
            Ok(())
        } else {
            Err("Not a hash".to_string())
        }
    }

    pub fn push<T>(&mut self, value: T) -> Result<(), String>
    where
        T: Into<Self>,
    {
        if let Self::Array(array) = self {
            array.push(value.into());
            Ok(())
        } else {
            Err("Not an array".to_string())
        }
    }

    pub fn to_untagged_json_string(&self) -> Result<String, serde_json::Error> {
        serde_json::to_string(
            &self
                .to_gray_matter_pod()
                .deserialize::<serde_json::Value>()?,
        )
    }

    // TODO: Figure out how to better deal with untagged so i don't have to do this crazy
    // conversion hack
    #[must_use] pub fn to_gray_matter_pod(&self) -> gray_matter::Pod {
        match self {
            Self::Array(array) => {
                gray_matter::Pod::Array(array.iter().map(Self::to_gray_matter_pod).collect())
            }
            Self::Hash(hash) => gray_matter::Pod::Hash(
                hash.iter()
                    .map(|(k, v)| (k.clone(), v.to_gray_matter_pod()))
                    .collect(),
            ),
            Self::String(s) => gray_matter::Pod::String(s.clone()),
            Self::Integer(i) => gray_matter::Pod::Integer(*i),
            Self::Float(f) => gray_matter::Pod::Float(*f),
            Self::Boolean(b) => gray_matter::Pod::Boolean(*b),
            Self::Null => gray_matter::Pod::Null,
        }
    }

    #[must_use] pub fn as_string(&self) -> Option<String> {
        match *self {
            Self::String(ref value) => Some(value.clone()),
            _ => None,
        }
    }

    #[must_use] pub const fn as_i64(&self) -> Option<i64> {
        match *self {
            Self::Integer(ref value) => Some(*value),
            _ => None,
        }
    }

    #[must_use] pub const fn as_f64(&self) -> Option<f64> {
        match *self {
            Self::Float(ref value) => Some(*value),
            _ => None,
        }
    }

    #[must_use] pub const fn as_bool(&self) -> Option<bool> {
        match *self {
            Self::Boolean(ref value) => Some(*value),
            _ => None,
        }
    }

    #[must_use] pub fn as_vec(&self) -> Option<Vec<Self>> {
        match *self {
            Self::Array(ref value) => Some(value.clone()),
            _ => None,
        }
    }

    #[must_use] pub fn as_hashmap(&self) -> Option<HashMap<String, Self>> {
        match *self {
            Self::Hash(ref value) => Some(value.clone()),
            _ => None,
        }
    }
}

impl std::fmt::Display for Pod {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Null => write!(f, "NULL"),
            Self::String(ref value) => write!(f, "{value}"),
            Self::Integer(ref value) => write!(f, "{value}"),
            Self::Float(ref value) => write!(f, "{value}"),
            Self::Boolean(ref value) => write!(f, "{value}"),
            _ => write!(f, "{}", self.to_untagged_json_string().unwrap()),
        }
    }
}

//impl ToString for Pod {
//    fn to_string(&self) -> String {
//        match self {
//            Pod::Null => "NULL".to_string(),
//            Pod::String(ref value) => value.clone(),
//            Pod::Integer(ref value) => value.to_string(),
//            Pod::Float(ref value) => value.to_string(),
//            Pod::Boolean(ref value) => value.to_string(),
//            _ => self.to_json_string().unwrap(),
//        }
//    }
//}

impl From<Pod> for String {
    fn from(val: Pod) -> Self {
        val.as_string().unwrap()
    }
}

impl From<Pod> for i64 {
    fn from(val: Pod) -> Self {
        val.as_i64().unwrap()
    }
}

impl From<Pod> for f64 {
    fn from(val: Pod) -> Self {
        val.as_f64().unwrap()
    }
}

impl From<Pod> for bool {
    fn from(val: Pod) -> Self {
        val.as_bool().unwrap()
    }
}

impl From<Pod> for Vec<Pod> {
    fn from(val: Pod) -> Self {
        val.as_vec().unwrap()
    }
}

impl From<Pod> for HashMap<String, Pod> {
    fn from(val: Pod) -> Self {
        val.as_hashmap().unwrap()
    }
}

impl From<i64> for Pod {
    fn from(val: i64) -> Self {
        Self::Integer(val)
    }
}

impl From<f64> for Pod {
    fn from(val: f64) -> Self {
        Self::Float(val)
    }
}

impl From<String> for Pod {
    fn from(val: String) -> Self {
        Self::String(val)
    }
}

impl From<bool> for Pod {
    fn from(val: bool) -> Self {
        Self::Boolean(val)
    }
}

impl From<Vec<Self>> for Pod {
    fn from(val: Vec<Self>) -> Self {
        Self::Array(val)
    }
}

impl From<HashMap<String, Self>> for Pod {
    fn from(val: HashMap<String, Self>) -> Self {
        Self::Hash(val)
    }
}
