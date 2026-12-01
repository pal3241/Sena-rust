//! Serialization support for Sena protocol.

use std::fmt;
use serde::{Deserialize, Serialize, Serializer, Deserializer};
use serde::de::{self, Visitor};
use bytes::Bytes;
use crate::envelope::CompressionAlgorithm;

/// Supported serialization formats.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum SerializationFormat {
    Json,
    MessagePack,
    Bincode,
    Cbor,
}

impl Default for SerializationFormat {
    fn default() -> Self {
        Self::Json
    }
}

impl SerializationFormat {
    /// Get the content type for this format.
    pub fn content_type(&self) -> &'static str {
        match self {
            Self::Json => "application/json",
            Self::MessagePack => "application/msgpack",
            Self::Bincode => "application/octet-stream",
            Self::Cbor => "application/cbor",
        }
    }

    /// Get file extension for this format.
    pub fn extension(&self) -> &'static str {
        match self {
            Self::Json => "json",
            Self::MessagePack => "msgpack",
            Self::Bincode => "bin",
            Self::Cbor => "cbor",
        }
    }
}

/// Trait for types that can be serialized with the protocol.
pub trait Serializable: Serialize + for<'de> Deserialize<'de> + Send + Sync {
    fn serialize(&self, format: SerializationFormat) -> Result<Bytes, SerializationError> {
        match format {
            SerializationFormat::Json => {
                let json = serde_json::to_vec(self)?;
                Ok(Bytes::from(json))
            }
            SerializationFormat::MessagePack => {
                let data = rmp_serde::to_vec(self)?;
                Ok(Bytes::from(data))
            }
            SerializationFormat::Bincode => {
                let data = bincode::serialize(self)?;
                Ok(Bytes::from(data))
            }
            SerializationFormat::Cbor => {
                let mut data = Vec::new();
                ciborium::into_writer(self, &mut data)?;
                Ok(Bytes::from(data))
            }
        }
    }

    fn deserialize(data: &[u8], format: SerializationFormat) -> Result<Self, SerializationError>
    where
        Self: Sized,
    {
        match format {
            SerializationFormat::Json => {
                Ok(serde_json::from_slice(data)?)
            }
            SerializationFormat::MessagePack => {
                Ok(rmp_serde::from_slice(data)?)
            }
            SerializationFormat::Bincode => {
                Ok(bincode::deserialize(data)?)
            }
            SerializationFormat::Cbor => {
                Ok(ciborium::from_reader(data)?)
            }
        }
    }
}

/// Serialization error.
#[derive(Debug, thiserror::Error)]
pub enum SerializationError {
    #[error("JSON serialization error: {0}")]
    Json(#[from] serde_json::Error),

    #[error("MessagePack serialization error: {0}")]
    MessagePack(#[from] rmp_serde::encode::Error),

    #[error("Bincode serialization error: {0}")]
    Bincode(#[from] bincode::Error),

    #[error("CBOR serialization error: {0}")]
    Cbor(#[from] ciborium::serde::Error),

    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),

    #[error("Unsupported format: {0}")]
    UnsupportedFormat(String),
}

/// Compressed data wrapper.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CompressedData {
    pub algorithm: CompressionAlgorithm,
    pub original_size: usize,
    pub compressed_size: usize,
    pub data: Bytes,
}

impl CompressedData {
    pub fn compress(data: &[u8], algorithm: CompressionAlgorithm) -> Result<Self, CompressionError> {
        let compressed = match algorithm {
            CompressionAlgorithm::None => data.to_vec(),
            CompressionAlgorithm::Lz4 => {
                let mut compressed = Vec::new();
                lz4_flex::compress_prepend_size(data, &mut compressed);
                compressed
            }
            CompressionAlgorithm::Zstd => {
                zstd::encode_all(data, 3)?
            }
            CompressionAlgorithm::Gzip => {
                use flate2::write::GzEncoder;
                use flate2::Compression;
                use std::io::Write;
                let mut encoder = GzEncoder::new(Vec::new(), Compression::default());
                encoder.write_all(data)?;
                encoder.finish()?
            }
        };

        Ok(Self {
            algorithm,
            original_size: data.len(),
            compressed_size: compressed.len(),
            data: Bytes::from(compressed),
        })
    }

    pub fn decompress(&self) -> Result<Vec<u8>, CompressionError> {
        match self.algorithm {
            CompressionAlgorithm::None => Ok(self.data.to_vec()),
            CompressionAlgorithm::Lz4 => {
                Ok(lz4_flex::decompress_size_prepended(&self.data)?)
            }
            CompressionAlgorithm::Zstd => {
                Ok(zstd::decode_all(&self.data[..])?)
            }
            CompressionAlgorithm::Gzip => {
                use flate2::read::GzDecoder;
                use std::io::Read;
                let mut decoder = GzDecoder::new(&self.data[..]);
                let mut decompressed = Vec::new();
                decoder.read_to_end(&mut decompressed)?;
                Ok(decompressed)
            }
        }
    }

    pub fn compression_ratio(&self) -> f32 {
        if self.original_size == 0 {
            1.0
        } else {
            self.compressed_size as f32 / self.original_size as f32
        }
    }
}

/// Compression error.
#[derive(Debug, thiserror::Error)]
pub enum CompressionError {
    #[error("LZ4 error: {0}")]
    Lz4(#[from] lz4_flex::block::DecompressError),

    #[error("Zstd error: {0}")]
    Zstd(#[from] std::io::Error),

    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),
}

/// Serializer for envelopes with automatic format detection.
pub struct EnvelopeSerializer {
    default_format: SerializationFormat,
    compression_threshold: usize,
    compression_algorithm: CompressionAlgorithm,
}

impl EnvelopeSerializer {
    pub fn new() -> Self {
        Self {
            default_format: SerializationFormat::Json,
            compression_threshold: 1024,
            compression_algorithm: CompressionAlgorithm::Lz4,
        }
    }

    pub fn with_format(mut self, format: SerializationFormat) -> Self {
        self.default_format = format;
        self
    }

    pub fn with_compression(mut self, threshold: usize, algorithm: CompressionAlgorithm) -> Self {
        self.compression_threshold = threshold;
        self.compression_algorithm = algorithm;
        self
    }

    pub fn serialize<T: Serializable>(&self, envelope: &crate::envelope::Envelope<T>) -> Result<Bytes, SerializationError> {
        let data = envelope.serialize(self.default_format)?;

        let header = &envelope.header;
        let mut final_header = header.clone();

        if data.len() >= self.compression_threshold && self.compression_algorithm != CompressionAlgorithm::None {
            let compressed = CompressedData::compress(&data, self.compression_algorithm)?;
            final_header.compression = Some(self.compression_algorithm);
            let envelope_with_compressed = crate::envelope::Envelope {
                header: final_header,
                payload: compressed,
            };
            envelope_with_compressed.serialize(self.default_format)
        } else {
            Ok(data)
        }
    }

    pub fn deserialize<T: Serializable>(&self, data: &[u8]) -> Result<crate::envelope::Envelope<T>, SerializationError> {
        let envelope: crate::envelope::Envelope<serde_json::Value> =
            crate::envelope::Envelope::deserialize(data, self.default_format)?;

        let payload = if let Some(compression) = envelope.header.compression {
            if compression != CompressionAlgorithm::None {
                let compressed: CompressedData = serde_json::from_value(envelope.payload)?;
                let decompressed = compressed.decompress()?;
                T::deserialize(&decompressed, self.default_format)?
            } else {
                T::deserialize(&serde_json::to_vec(&envelope.payload)?, self.default_format)?
            }
        } else {
            T::deserialize(&serde_json::to_vec(&envelope.payload)?, self.default_format)?
        };

        Ok(crate::envelope::Envelope {
            header: envelope.header,
            payload,
        })
    }
}

impl Default for EnvelopeSerializer {
    fn default() -> Self {
        Self::new()
    }
}

/// Serialize UUID as string.
pub fn serialize_uuid_as_string<S>(uuid: &Uuid, serializer: S) -> Result<S::Ok, S::Error>
where
    S: Serializer,
{
    serializer.serialize_str(&uuid.to_string())
}

/// Deserialize UUID from string.
pub fn deserialize_uuid_from_string<'de, D>(deserializer: D) -> Result<Uuid, D::Error>
where
    D: Deserializer<'de>,
{
    struct UuidVisitor;

    impl<'de> Visitor<'de> for UuidVisitor {
        type Value = Uuid;

        fn expecting(&self, formatter: &mut fmt::Formatter) -> fmt::Result {
            formatter.write_str("a UUID string")
        }

        fn visit_str<E>(self, v: &str) -> Result<Self::Value, E>
        where
            E: de::Error,
        {
            Uuid::parse_str(v).map_err(de::Error::custom)
        }
    }

    deserializer.deserialize_str(UuidVisitor)
}

/// Serialize DateTime as RFC3339 string.
pub fn serialize_datetime_rfc3339<S>(dt: &chrono::DateTime<chrono::Utc>, serializer: S) -> Result<S::Ok, S::Error>
where
    S: Serializer,
{
    serializer.serialize_str(&dt.to_rfc3339())
}

/// Deserialize DateTime from RFC3339 string.
pub fn deserialize_datetime_rfc3339<'de, D>(deserializer: D) -> Result<chrono::DateTime<chrono::Utc>, D::Error>
where
    D: Deserializer<'de>,
{
    struct DateTimeVisitor;

    impl<'de> Visitor<'de> for DateTimeVisitor {
        type Value = chrono::DateTime<chrono::Utc>;

        fn expecting(&self, formatter: &mut fmt::Formatter) -> fmt::Result {
            formatter.write_str("an RFC3339 datetime string")
        }

        fn visit_str<E>(self, v: &str) -> Result<Self::Value, E>
        where
            E: de::Error,
        {
            chrono::DateTime::parse_from_rfc3339(v)
                .map(|dt| dt.with_timezone(&chrono::Utc))
                .map_err(de::Error::custom)
        }
    }

    deserializer.deserialize_str(DateTimeVisitor)
}

use uuid::Uuid;