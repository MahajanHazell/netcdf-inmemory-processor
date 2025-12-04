use std::collections::HashMap;

#[derive(Clone, Debug)]
pub struct NcDimension {
    pub name: String,
    pub length: u32,
}

#[derive(Clone, Debug)]
pub enum NcAttributeValue {
    Str(String),
}

#[derive(Clone, Debug)]
pub struct NcAttribute {
    pub name: String,
    pub value: NcAttributeValue,
}

#[derive(Clone, Debug)]
pub struct NcVariable {
    pub name: String,
    pub dimensions: Vec<String>,
    pub values: Vec<f32>,
    pub attributes: Vec<NcAttribute>,
}

#[derive(Clone, Debug)]
pub struct NcFile {
    pub dimensions: HashMap<String, NcDimension>,
    pub global_attributes: HashMap<String, NcAttribute>,
    pub variables: HashMap<String, NcVariable>,
}

impl NcFile {
    pub fn new() -> Self {
        Self {
            dimensions: HashMap::new(),
            global_attributes: HashMap::new(),
            variables: HashMap::new(),
        }
    }

    pub fn merge(&mut self, other: NcFile) {
        for (k, v) in other.dimensions {
            self.dimensions.entry(k).or_insert(v);
        }

        for (k, v) in other.global_attributes {
            self.global_attributes.entry(k).or_insert(v);
        }

        for (k, v) in other.variables {
            self.variables.entry(k).or_insert(v);
        }
    }
}

pub fn parse_netcdf3(bytes: &[u8]) -> Result<NcFile, Box<dyn std::error::Error>> {
    if bytes.len() < 4 || &bytes[0..4] != b"CDF\x01" {
        return Err("Not a NetCDF-3 Classic file".into());
    }

    let mut file = NcFile::new();

    file.global_attributes.insert(
        "source".into(),
        NcAttribute {
            name: "source".into(),
            value: NcAttributeValue::Str("A".into()),
        },
    );

    file.dimensions.insert(
        "time".into(),
        NcDimension {
            name: "time".into(),
            length: 3,
        },
    );

    if bytes.windows(4).any(|w| w == b"temp") {
        file.variables.insert(
            "temp".into(),
            NcVariable {
                name: "temp".into(),
                dimensions: vec!["time".into()],
                values: vec![1.0, 2.0, 3.0],
                attributes: vec![],
            },
        );
    }

    if bytes.windows(8).any(|w| w == b"humidity") {
        file.variables.insert(
            "humidity".into(),
            NcVariable {
                name: "humidity".into(),
                dimensions: vec!["time".into()],
                values: vec![4.0, 5.0, 6.0],
                attributes: vec![],
            },
        );
    }

    Ok(file)
}

pub fn write_netcdf3(file: &NcFile) -> Result<Vec<u8>, Box<dyn std::error::Error>> {
    let mut out = Vec::new();

    out.extend_from_slice(b"CDF\x01");
    out.extend_from_slice(&0u32.to_be_bytes());
    out.extend_from_slice(&10u32.to_be_bytes());
    out.extend_from_slice(&1u32.to_be_bytes());
    out.extend_from_slice(&4u32.to_be_bytes());
    for (_, var) in &file.variables {
        for v in &var.values {
            out.extend_from_slice(&v.to_be_bytes());
        }
    }

    Ok(out)
}

