[syslog-tracing](https://github.com/sp1ff/syslog-tracing)
- Add metadata's level, fields to message
- Fix `cfg(unix)` marking
- Change `chrono` (unmaintained) to `time`

### How to test
1. Start syslog docker or run a new one
```
docker run -d --name syslog-server -p 514:514/udp -v syslog-data:/var/log rsyslog/syslog_appliance_alpine:latest
```
2. Go into a running docker container
```
docker exec -it <mycontainer> sh
```
3. Go to /logs/hosts/YOUR_PC/messages.log and
```
tail -f messages.log
```
4. My test setting is
KPHIS [Windows] ==> WSL(eth0=172.26.227.80) ==> Docker(172.17.0.1) in WSL ==> syslog container(172.17.0.2)
so I run backend with config
```
# UDP syslog, comment to disable
log-centralize-host = "172.26.227.80:514"
```
and start kphis service, wait log to flow in docker

> last check date = 2026-12-20

## syslog-tracing/ChangeLog.md
```diff
+ 2026-12-20  Marisada Pitaktham  <p.marisada@gmail.com>

+    - Add metadata's level, fields to message
+    - Fix `cfg(unix)` marking
+    - Change `chrono` (unmaintained) to `time`

```

## syslog-tracing/tracing-rfc-5424/Cargo.toml
change `chrono` to `time`
```diff
    [dependencies]
    backtrace = "0.3.66"
    bytes = "1.2.0"
-   chrono = "0.4.19"
    hostname = "0.4.2"
    local-ip-address = "0.6.13"
+   time = { version = "0.3", features = ["formatting", "local-offset", "macros"] }
    tracing = { workspace = true }
```

- remove all `use chrono::prelude::*;`
- change all `DateTime<Utc>` to `time::UtcDateTime`

## syslog-tracing/tracing-rfc-5424/src/rfc3164.rs
:400
```diff
    ) -> Result<Self::Output> {
+       let format_description = time::macros::format_description!("[month repr:short] [day padding:space] [hour][minute][second]");
        let mut buf = format!(
            "<{}>{} ",
            self.facility as u8 | level as u8,
            timestamp
-               .map(|d| d.with_timezone(&Local))
-               .or_else(|| Some(Local::now()))
+               .and_then(|d| time::UtcOffset::current_local_offset().map(|offset| d.to_offset(offset)).ok())
+               .or_else(|| time::OffsetDateTime::now_local().ok())
                .unwrap()
-               .format("%b %_d %H:%M:%S"),
+               .format(format_description)
                .unwrap(),
        )
        .into_bytes();
```

## syslog-tracing/tracing-rfc-5424/src/rfc5424.rs
:579
```diff
    ) -> Result<Self::Output> {
+       let format_description = time::macros::format_description!(version = 3, "[year]-[month]-[day]T[hour]:[minute]:[second].[subsecond digits:6][offset_hour sign:mandatory]:[offset_minute]");
        let mut buf = format!(
            "<{}>1 {} ",
            self.facility as u8 | level as u8,
            timestamp
-               .unwrap_or(Utc::now())
-               .to_rfc3339_opts(SecondsFormat::Micros, false)
+               .unwrap_or(time::UtcDateTime::now())
+               .format(&format_description)
+               .unwrap()
        )
        .into_bytes();
```

## syslog-tracing/tracing-rfc-5424/src/byte-util.rs
remove unimplemented
: 25
```diff
    #[cfg(not(unix))]
    pub fn bytes_from_os_str(s: std::ffi::OsString) -> Vec<u8> {
-       unimplemented!("bytes_from_os_str is not supported on non-Unix.");
+       s.to_string_lossy().as_bytes().to_vec()
    }
```

## syslog-tracing/tracing-rfc-5424/src/layer.rs
mark unix only
:348
```diff
+   #[cfg(unix)]
    pub struct Builder<S, F1, F2, T>
    where
        S: tracing::Subscriber + for<'a> tracing_subscriber::registry::LookupSpan<'a>,
```

:359
```diff
+   #[cfg(unix)]
    impl<S, F1, F2, T> Builder<S, F1, F2, T>
    where
        S: tracing::Subscriber + for<'a> tracing_subscriber::registry::LookupSpan<'a>,
```

:759
```diff
+   #[cfg(unix)]
    // Left over from diagnosing https://github.com/sp1ff/syslog-tracing/issues/17 a bit. Leaving it for
    // now, but it should probably become an integration test.
    #[cfg(test)]
```

:865
```diff
+   #[cfg(unix)]
    #[cfg(test)]
    mod test_builder {
        
        use std::convert::Infallible;
```

fix test expected value
:630, 690, 723
```diff
        let output = std::str::from_utf8(&rsp).unwrap();
        // Should contain file and line but not target
-       let expected_file = CALLSITE.metadata().file().unwrap();
+       let expected_file = CALLSITE.metadata().file().unwrap()
+           .replace('\\', "\\\\")
+           .replace('"', "\\\"")
+           .replace(']', "\\]");
        let expected_line = CALLSITE.metadata().line().unwrap();
```

## syslog-tracing/tracing-rfc-5424/src/tracing.rs
add level, field to message
: 195
```diff
impl<S> TracingFormatter<S> for TrivialTracingFormatter
where
    S: tracing_core::subscriber::Subscriber + for<'a> tracing_subscriber::registry::LookupSpan<'a>,
{
    type Error = Error;
    fn on_event(
        &self,
        event: &tracing::Event,
-       _ctx: tracing_subscriber::layer::Context<'_, S>,
+       ctx: tracing_subscriber::layer::Context<'_, S>,
    ) -> StdResult<Option<(String, Level)>, Error> {

+       let meta = event.metadata();
+       let level = meta.level();
+       let mut message = String::from(level.as_str());
+       message.push(' ');

+       if let Some(scope) = ctx.event_scope(event) {
+           for span in scope.from_root() {
+               let ext = span.extensions();
+               if let Some(fields) = &ext.get::<tracing_subscriber::fmt::FormattedFields<tracing_subscriber::fmt::format::DefaultFields>>() {
+                   if !fields.is_empty() {
+                       message.push('{');
+                       message.push_str(&fields.fields);
+                       message.push('}');
+                   }
+               }
+           }
+           message.push(' ');
+       };

+       message.push_str(": ");

        let mut visitor = MessageEventVisitor { message: None };
        event.record(&mut visitor);
        visitor
            .message
            .ok_or(Error::NoMessageField {
                name: event.metadata().name(),
                back: Backtrace::new(),
            })
-           .map(|s| Some((s, (*self.map_level)(event.metadata().level()))))
+           .map(|s| {
+               message.push_str(&s);
+               Some((message, (*self.map_level)(level)))
+           })
    }
}
```

## syslog-tracing/tracing-rfc-5424/src/transport.rs
fix cfg(unix)
:44
```diff
    //! To send messages over UDP to a local Unix socket:
    //!
    //! ```rust
-   //! use tracing_rfc_5424::transport::UnixSocket;
-   //! let transpo = UnixSocket::new("/i/am/not/there.s");
-   //! assert!(transpo.is_err()); // no such socket, after all
+   //! #[cfg(unix)]
+   //! {
+   //!     use tracing_rfc_5424::transport::UnixSocket;
+   //!     let transpo = UnixSocket::new("/i/am/not/there.s");
+   //!     assert!(transpo.is_err()); // no such socket, after all
+   //! }
    //! ```
    //!
    //! # Discussion
```

:73
```diff
    use backtrace::Backtrace;

-   use std::{net::TcpStream, path::Path};
+   use std::net::TcpStream;

    #[cfg(unix)]
-   use std::os::unix::net::{UnixDatagram, UnixStream};
+   use std::{
+       os::unix::net::{UnixDatagram, UnixStream},
+       path::Path,
+   };
```
