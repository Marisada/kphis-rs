[cryptography-rs](https://github.com/indygreg/cryptography-rs)
410c6512b317857dd905968984b15f2ee7a56d11
- change blocking reqwest client to `ureq` client to prevent calling blocking task in tokio async thread
- replace non-pq `ring` with `aws-lc-rs` crate
- replace unmaintained `chrono` with `time` crate
- change github action schedule and clippy test
> cargo test --workspace
> cargo clippy --workspace --all-targets
> cargo clippy --workspace --all-targets --no-default-features --features reqwest
> cargo clippy --workspace --all-targets --no-default-features --features ureq
> last check date = 2026-12-20

## cryptographic-message-syntax/Cargo.toml
```diff
  reqwest = { version = "0.13.2", default-features = false, features = ["blocking", "rustls"], optional = true }
+ ureq = { version = "3", optional = true }
```

```diff
-   bcder = "0.7.6"
-   bytes = "1.11.1"
-   chrono = { version = "0.4.44", default-features = false }
-   hex = "0.4.3"
-   pem = "3.0.6"
-   reqwest = { version = "0.13.2", default-features = false, features = ["blocking", "rustls"], optional = true }
-   ring = "0.17.14"
-   signature = { version = "2.2.0", features = ["std"] }
+   aws-lc-rs = "1"
+   bcder = "0.7"
+   bytes = "1"
+   hex = "0.4"
+   pem = "4"
+   reqwest = { version = "0.13", default-features = false, features = ["blocking", "rustls"], optional = true }
+   signature = "3"
+   time = "0.3"

    [features]
-   default = ["http"]
-   http = ["dep:reqwest"]
+   default = ["reqwest"]
+   reqwest = ["dep:reqwest"]
+   ureq = ["dep:ureq"]
```

## cryptographic-message-syntax/src/lib.rs

add this to prevent enabled both `reqwest` and `ureq` feature at the same time
```rust
#[cfg(all(feature = "reqwest", feature = "ureq"))]
compile_error!("feature \"reqwest\" and feature \"ureq\" cannot be enabled at the same time");
```

:79, 81, 84, 182, 240, 269 (all cfg)
```diff
-   #[cfg(feature = "http")]
+   #[cfg(any(feature = "reqwest", feature = "ureq"))]
```

edit all matched
```diff
-   ring::{
+   aws_lc_rs::{

-   chrono::DateTime::
+   time::UtcDateTime::

-   chrono::DateTime<chrono::Utc>
+   time::UtcDateTime
```

:34 add
```rust
#[cfg(feature = "reqwest")]
use reqwest::IntoUrl;

#[cfg(feature = "ureq")]
use ureq::http;
```

:73
```diff
    /// Time-Stamp Protocol (TSP) server HTTP URL to use.
+   #[cfg(feature = "reqwest")]
    time_stamp_url: Option<reqwest::Url>,
+   /// Time-Stamp Protocol (TSP) server HTTP URL to use.
+   #[cfg(feature = "ureq")]
+   time_stamp_url: Option<http::Uri>,
```

:176
```diff
+   #[cfg(feature = "reqwest")]
-   pub fn time_stamp_url(mut self, url: impl IntoUrl) -> Result<Self, reqwest::Error> {
+   pub fn time_stamp_url(mut self, url: impl IntoUrl) -> Result<Self, TimeStampError> {
```

add
```rust
    /// Obtain a time-stamp token from a server.
    ///
    /// If this is called, the URL must be a server implementing the Time-Stamp Protocol
    /// (TSP) as defined by RFC 3161. At signature generation time, the server will be
    /// contacted and the time stamp token response will be added as an unsigned attribute
    /// on the [SignedData] instance.
    #[cfg(feature = "ureq")]
    pub fn time_stamp_url<T>(mut self, url: T) -> Result<Self, TimeStampError>
    where
        http::Uri: TryFrom<T>,
    {
        let uri = http::Uri::try_from(url)
            .map_err(|_| TimeStampError::Http(String::from("Invalid Uri")))?;
        self.time_stamp_url = Some(uri);
        Ok(self)
    }
```

## cryptographic-message-syntax/src/time_stamp_protocol.rs

edit all matched
```diff
-   ring::rand::SecureRandom,
+   aws_lc_rs::rand::SecureRandom,
```

:20
```diff
-    reqwest::IntoUrl,
```

:24 add
```rust
#[cfg(feature = "reqwest")]
use reqwest::IntoUrl;

#[cfg(feature = "ureq")]
use ureq::http;
```

:36
```diff
pub enum TimeStampError {
    Io(std::io::Error),
+   #[cfg(feature = "reqwest")]
    Reqwest(reqwest::Error),
+   #[cfg(feature = "ureq")]
+   Ureq(ureq::Error),
    Asn1Decode(DecodeError<Infallible>),
-   Http(&'static str),
+   Http(String),
    Random,
```

:52
```diff
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Io(e) => f.write_fmt(format_args!("I/O error: {}", e)),
+           #[cfg(feature = "reqwest")]
            Self::Reqwest(e) => f.write_fmt(format_args!("HTTP error: {}", e)),
+           #[cfg(feature = "ureq")]
+           Self::Ureq(e) => f.write_fmt(format_args!("HTTP client error: {}", e)),
            Self::Asn1Decode(e) => f.write_fmt(format_args!("ASN.1 decode error: {}", e)),
```

:79
```diff
+   #[cfg(feature = "reqwest")]
    impl From<reqwest::Error> for TimeStampError {
        fn from(e: reqwest::Error) -> Self {
            Self::Reqwest(e)
        }
    }

+   #[cfg(feature = "ureq")]
+   impl From<ureq::Error> for TimeStampError {
+       fn from(e: ureq::Error) -> Self {
+           Self::Ureq(e)
+       }
+   }

+   #[cfg(feature = "ureq")]
+   impl From<http::Error> for TimeStampError {
+       fn from(e: http::Error) -> Self {
+           Self::Http(e.to_string())
+       }
+   }
```

:179
```diff
+   #[cfg(feature = "reqwest")]
    pub fn time_stamp_request_http(
        url: impl IntoUrl,
        request: &TimeStampReq,
```

:212
```diff
        // Verify nonce was reflected, if present.
-       if res.is_success() {
-           if let Some(tst_info) = res.tst_info()? {
-               if tst_info.nonce != request.nonce {
-                   return Err(TimeStampError::NonceMismatch);
-               }
-           }
+       if res.is_success() && let Some(tst_info) = res.tst_info()? && tst_info.nonce != request.nonce {
+           return Err(TimeStampError::NonceMismatch);
+       }
```

:221 time_stamp_request_http()
```diff
    } else {
-       Err(TimeStampError::Http("bad HTTP response"))
+       Err(TimeStampError::Http(String::from("bad HTTP response")))
    }
```

Add
```rust
/// Send a [TimeStampReq] to a server via HTTP.
#[cfg(feature = "ureq")]
pub fn time_stamp_request_http<T>(
    url: T,
    request: &TimeStampReq,
) -> Result<TimeStampResponse, TimeStampError>
where
    http::Uri: TryFrom<T>,
    <http::Uri as TryFrom<T>>::Error: Into<http::Error>,
{
    let mut body = Vec::<u8>::new();
    request
        .encode_ref()
        .write_encoded(bcder::Mode::Der, &mut body)?;

    let req = http::Request::post(url)
        .header("Content-Type", HTTP_CONTENT_TYPE_REQUEST)
        .body(body)?;
    let mut response = ureq::run(req)?;

    if response.status().is_success()
        && response.headers().get("Content-Type")
            == Some(&http::header::HeaderValue::from_static(
                HTTP_CONTENT_TYPE_RESPONSE,
            ))
    {
        let response_bytes = response.body_mut().read_to_vec()?;

        let res = TimeStampResponse(Constructed::decode(
            response_bytes.as_ref(),
            bcder::Mode::Der,
            TimeStampResp::take_from,
        )?);

        // Verify nonce was reflected, if present.
        if res.is_success() && let Some(tst_info) = res.tst_info()? && tst_info.nonce != request.nonce {
            return Err(TimeStampError::NonceMismatch);
        }

        Ok(res)
    } else {
        Err(TimeStampError::Http(String::from("bad HTTP response")))
    }
}
```

:279
```diff
+   #[cfg(feature = "reqwest")]
    pub fn time_stamp_message_http(
        url: impl IntoUrl,
        message: &[u8],
        digest_algorithm: DigestAlgorithm,
    ) -> Result<TimeStampResponse, TimeStampError> {
-       let mut h = digest_algorithm.digester();
-       h.update(message);
-       let digest = h.finish();

-       let mut random = [0u8; 8];
-       ring::rand::SystemRandom::new()
-           .fill(&mut random)
-           .map_err(|_| TimeStampError::Random)?;

-       let request = TimeStampReq {
-           version: Integer::from(1),
-           message_imprint: MessageImprint {
-               hash_algorithm: digest_algorithm.into(),
-               hashed_message: OctetString::new(bytes::Bytes::copy_from_slice(digest.as_ref())),
-           },
-           req_policy: None,
-           nonce: Some(Integer::from(u64::from_le_bytes(random))),
-           cert_req: Some(true),
-           extensions: None,
-       };

+       let request = create_request(message, digest_algorithm)?;
        time_stamp_request_http(url, &request)
    }
```

:288 add
```rust

/// Send a Time-Stamp request for a given message to an HTTP URL.
///
/// This is a wrapper around [time_stamp_request_http] that constructs the low-level
/// ASN.1 request object with reasonable defaults.
#[cfg(feature = "ureq")]
pub fn time_stamp_message_http<T>(
    url: T,
    message: &[u8],
    digest_algorithm: DigestAlgorithm,
) -> Result<TimeStampResponse, TimeStampError>
where
    http::Uri: TryFrom<T>,
    <http::Uri as TryFrom<T>>::Error: Into<http::Error>,
{
    let request = create_request(message, digest_algorithm)?;
    time_stamp_request_http(url, &request)
}

fn create_request(
    message: &[u8],
    digest_algorithm: DigestAlgorithm,
) -> Result<TimeStampReq, TimeStampError> {
    let mut h = digest_algorithm.digester();
    h.update(message);
    let digest = h.finish();

    let mut random = [0u8; 8];
    ring::rand::SystemRandom::new()
        .fill(&mut random)
        .map_err(|_| TimeStampError::Random)?;

    Ok(TimeStampReq {
        version: Integer::from(1),
        message_imprint: MessageImprint {
            hash_algorithm: digest_algorithm.into(),
            hashed_message: OctetString::new(bytes::Bytes::copy_from_slice(digest.as_ref())),
        },
        req_policy: None,
        nonce: Some(Integer::from(u64::from_le_bytes(random))),
        cert_req: Some(true),
        extensions: None,
    })
}
```

## cryptographic-message-syntax/src/asn1/rfc5652.rs
: 1407
```diff
-   impl From<Time> for chrono::DateTime<chrono::Utc> {
+   impl From<Time> for time::UtcDateTime {
        fn from(t: Time) -> Self {
            match t {
                Time::UtcTime(utc) => *utc,
```
## x509-certificate/Cargo.toml
all matched
```diff
- bcder = "0.7.6"
- bytes = "1.11.1"
- chrono = { version = "0.4.44", default-features = false, features = ["clock"] }
- der = { version = "0.7.10", features = ["alloc", "zeroize"] }
- hex = "0.4.3"
- pem = "3.0.6"
- ring = "0.17.14"
- signature = { version = "2.2.0", features = ["std"] }
- spki = { version = "0.7.3", features = ["alloc"] }
- thiserror = "2.0.18"
- zeroize = { version = "1.8.2", features = ["derive"] }
+ aws-lc-rs = "1"
+ bcder = "0.7"
+ bytes = "1"
+ der = { version = "0.8", features = ["alloc", "zeroize"] }
+ hex = "0.4"
+ pem = "4"
+ signature = "3"
+ spki = { version = "0.8", features = ["alloc"] }
+ thiserror = "2"
+ time = { version = "0.3", features = ["formatting", "macros"] }
+ zeroize = { version = "1", features = ["derive"] }
```

## x509-certificate/src/algorithm.rs
all matched
```diff
-   ring::{
+   aws_lc_rs::{
```

## x509-certificate/src/lib.rs
all matched
```diff
-   ring::error
+   aws_lc_rs:error
```

## x509-certificate/src/rfc5958.rs
all matched (please remove unused argument yourself)
```diff
-   ring::
+   aws_lc_rs::
```

## x509-certificate/src/signing.rs
all matched (please remove unused argument yourself)
```diff
-   ring::
+   aws_lc_rs::
```

:27
```diff
- reqwest::IntoUrl,
```

:144
```diff
-               let mut signature = vec![0; kp.ring_pair.public().modulus_len()];
+               let mut signature = vec![0; kp.ring_pair.public_key().modulus_len()];
```

:331
```diff
-           if let Some(signing_certificate) = &signer.signing_certificate {
-               if !seen_certificates.iter().any(|x| x == signing_certificate) {
+           if let Some(signing_certificate) = &signer.signing_certificate
+               && !seen_certificates.iter().any(|x| x == signing_certificate) {
                    seen_certificates.push(signing_certificate.clone());
-               }
            }
```

## x509-certificate/src/certificate.rs
all matched (please remove unused argument yourself)
```diff
-   ring::
+   aws_lc_rs::

- DateTime<Utc>
+ time::UtcDateTime

- Utc::now()
+ time::UtcDateTime::now()

- chrono::DateTime<Utc>
+ time::UtcDateTime

- Duration
+ time::Duration
```

## x509-certificate/src/asn1time.rs
all matched (please remove unused argument yourself)
```diff
- chrono::DateTime<chrono::Utc>
+ time::UtcDateTime

- chrono::FixedOffset
+ time::UtcOffset

- chrono::NaiveDateTime
+ time::PlainDateTime

- .month(),
+ .month() as u8,
```

:92
```diff
    impl Display for Zone {
        fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
+           let format_description = time::macros::format_description!(version = 3, "[offset_hour sign:mandatory][offset_minute]");
            match self {
                Self::Utc => f.write_str("Z"),
-               Self::Offset(offset) => f.write_str(format!("{}", offset).replace(':', "").as_str()),
+               Self::Offset(offset) => f.write_str(offset.format(&format_description).map_err(|_| std::fmt::Error)?),
            }
        }
    }
```

:310
```diff
    impl Display for GeneralizedTime {
        fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
+           let format_description = if self.fractional_seconds && self.time.millisecond() > 0 {
+               time::macros::format_description!(version = 3, "[year][month][day][hour][minute][second].[subsecond digits:3]")
+           } else {
+               time::macros::format_description!(version = 3, "[year][month][day][hour][minute][second]")
+           };
            let str = format!(
                "{}{}",
-               self.time.format(if self.fractional_seconds {
-                   "%Y%m%d%H%M%S%.f"
-               } else {
-                   "%Y%m%d%H%M%S"
-               }),
+               self.time.format(&format_description).map_err(|_| std::fmt::Error)?,
                self.timezone
            );
            write!(f, "{}", str)
        }
    }
```

:325
```diff
-   impl From<GeneralizedTime> for chrono::DateTime<chrono::Utc> {
+   impl From<GeneralizedTime> for time::UtcDateTime {
        fn from(gt: GeneralizedTime) -> Self {
            match gt.timezone {
                Zone::Utc => {
-                   chrono::DateTime::<chrono::Utc>::from_naive_utc_and_offset(gt.time, chrono::Utc)
+                   time::UtcDateTime::new(gt.time.date(), gt.time.time())
                }
-               Zone::Offset(offset) => {
-                   time::OffsetDateTime::new_in_offset(gt.time.date(), gt.time.time(), offset).to_utc()
-               }
+               Zone::Offset(offset) => chrono::DateTime::<chrono::Utc>::from_naive_utc_and_offset(
+                   gt.time.add(offset),
+                   chrono::Utc,
+               ),
            }
        }
    }

-   impl From<chrono::DateTime<chrono::Utc>> for GeneralizedTime {
-       fn from(utc: chrono::DateTime<chrono::Utc>) -> Self {
+   impl From<time::UtcDateTime> for GeneralizedTime {
+       fn from(utc: time::UtcDateTime) -> Self {
            Self {
-               time: utc.naive_utc(),
-               fractional_seconds: utc.timestamp_subsec_micros() > 0,
+               time: time::PlainDateTime::new(utc.date(), utc.time()),
+               fractional_seconds: utc.millisecond() > 0,
                timezone: Zone::Utc,
            }
        }
```

:177, :402
```diff
-       let month = u32::from_str(
+       let month = u8::from_str(
            std::str::from_utf8(&data[4..6]).map_err(|s| source.content_err(s.to_string()))?,
        )
        .map_err(|s| source.content_err(s.to_string()))?;
-       let day = u32::from_str(
+       let day = u8::from_str(
            std::str::from_utf8(&data[6..8]).map_err(|s| source.content_err(s.to_string()))?,
        )
        .map_err(|s| source.content_err(s.to_string()))?;
-       let hour = u32::from_str(
+       let hour = u8::from_str(
            std::str::from_utf8(&data[8..10]).map_err(|s| source.content_err(s.to_string()))?,
        )
        .map_err(|s| source.content_err(s.to_string()))?;
-       let minute = u32::from_str(
+       let minute = u8::from_str(
            std::str::from_utf8(&data[10..12]).map_err(|s| source.content_err(s.to_string()))?,
        )
        .map_err(|s| source.content_err(s.to_string()))?;
-       let second = u32::from_str(
+       let second = u8::from_str(
            std::str::from_utf8(&data[12..14]).map_err(|s| source.content_err(s.to_string()))?,
        )
```

:256
```diff
-                   let offset_hours = u32::from_str(
+                   let offset_hours = i32::from_str(
                        std::str::from_utf8(&remaining[1..3])
                            .map_err(|s| source.content_err(s.to_string()))?,
                    )
                    .map_err(|s| source.content_err(s.to_string()))?;
-                   let offset_minutes = u32::from_str(
-                       std::str::from_utf8(&remaining[3..])
+                   let offset_minutes = i32::from_str(
+                       std::str::from_utf8(&remaining[3..5])
                            .map_err(|s| source.content_err(s.to_string()))?,
                    )
                    .map_err(|s| source.content_err(s.to_string()))?;

-                   let offset_seconds = (offset_hours * 3600 + offset_minutes * 60) as i32;
+                   let offset_seconds = offset_hours * 3600 + offset_minutes * 60;

                    Zone::Offset(if east {
-                       chrono::FixedOffset::east_opt(offset_seconds)
-                           .ok_or_else(|| source.content_err("bad timezone time"))?
+                       time::UtcOffset::from_whole_seconds(offset_seconds)
+                           .map_err(|_| source.content_err("bad timezone time"))?
                    } else {
-                       chrono::FixedOffset::west_opt(offset_seconds)
-                           .ok_or_else(|| source.content_err("bad timezone offset"))?
+                       time::UtcOffset::from_whole_seconds(offset_seconds * -1)
+                           .map_err(|_| source.content_err("bad timezone offset"))?
                    })
                }
            }
        };

-       if let chrono::LocalResult::Single(dt) =
-           chrono::Utc.with_ymd_and_hms(year, month, day, hour, minute, second)
-       {
-           if let Some(dt) = dt.with_nanosecond(nano) {
-               Ok(Self {
-                   time: dt.naive_utc(),
-                   fractional_seconds: allow_fractional_seconds,
-                   timezone,
-               })
-           } else {
-               Err(source.content_err("invalid time value"))
-           }
-       } else {
-           Err(source.content_err("invalid datetime value"))
-       }
+       let m = time::Month::try_from(month).map_err(|_| source.content_err("bad month"))?;
+       let d = time::Date::from_calendar_date(year, m, day).map_err(|_| source.content_err("bad date"))?;
+       let t = time::Time::from_hms_nano(hour, minute, second, nano).map_err(|_| source.content_err("bad time"))?;

+       Ok(Self {
+           time: time::PlainDateTime::new(d, t),
+           fractional_seconds: allow_fractional_seconds,
+          timezone,
+       })
    }
}
```

:427
```diff
-       if let chrono::LocalResult::Single(dt) =
-           chrono::Utc.with_ymd_and_hms(year, month, day, hour, minute, second)
-       {
-           Ok(Self(dt))
-       } else {
-           Err(prim.content_err("invalid year month day hour minute second value"))
-       }
+       let m = time::Month::try_from(month).map_err(|_| prim.content_err("bad month"))?;
+       let d = time::Date::from_calendar_date(year, m, day).map_err(|_| prim.content_err("bad date"))?;
+       let t = time::Time::from_hms(hour, minute, second).map_err(|_| prim.content_err("bad time"))?;

+       Ok(Self(time::UtcDateTime::new(d, t)))
```

:476
```diff
    #[test]
    fn generalized_time() -> Result<(), ContentError> {
+       let utc = time::UtcDateTime::from_unix_timestamp(1643510772).unwrap();
        let gt = GeneralizedTime {
-           time: chrono::DateTime::from_timestamp(1643510772, 0)
-               .unwrap()
-               .naive_utc(),
+           time: time::PlainDateTime::new(utc.date(), utc.time()),
            fractional_seconds: false,
            timezone: Zone::Utc,
        };
        assert_eq!(gt.to_string(), "20220130024612Z");

        let gt = GeneralizedTime {
-           time: chrono::DateTime::from_timestamp(1643510772, 0)
-               .unwrap()
-               .naive_utc(),
+           time: time::PlainDateTime::new(utc.date(), utc.time()),
            fractional_seconds: false,
-           timezone: Zone::Offset(chrono::FixedOffset::east_opt(3600).unwrap()),
+           timezone: Zone::Offset(time::UtcOffset::from_whole_seconds(3600).unwrap()),
        };
        assert_eq!(gt.to_string(), "20220130024612+0100");

        let gt = GeneralizedTime {
-           time: chrono::DateTime::from_timestamp(1643510772, 0)
-               .unwrap()
-               .naive_utc(),
+           time: time::PlainDateTime::new(utc.date(), utc.time()),
            fractional_seconds: false,
-           timezone: Zone::Offset(chrono::FixedOffset::west_opt(7200).unwrap()),
+           timezone: Zone::Offset(time::UtcOffset::from_whole_seconds(-7200).unwrap()),
        };
        assert_eq!(gt.to_string(), "20220130024612-0200");

```

## .github/workflow/workspace.yml
:4
```diff
on:
  push:
  pull_request:
-  schedule:
-    - cron: '13 15 * * *'

        rust_toolchain:
          - 'stable'
          - 'beta'
          - 'nightly'
-         - '1.85.1'
+         - '1.88'

```

:50
```diff
      - name: Run Clippy
        if: ${{ matrix.rust_toolchain == 'stable' || matrix.rust_toolchain == 'beta' }}
        run: |
-         cargo clippy --workspace --all-targets --all-features
+         cargo clippy --workspace --all-targets
+         cargo clippy --workspace --all-targets --no-default-features --features ureq
```
