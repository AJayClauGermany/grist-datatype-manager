//! Keeps the sample documents of the web platform in step with this crate.

#[cfg(test)]
mod tests {
    use std::{env, fs, path::Path};

    #[test]
    fn samples_are_up_to_date() {
        let folder = Path::new("../../web/src/lib/platform/web/samples");
        for name in ["studio", "template"] {
            let document = Path::new("tests/fixtures")
                .join(name)
                .with_extension("grist");
            let document = app_grist::read(&document).unwrap();
            let sample = serde_json::to_string_pretty(&document).unwrap() + "\n";
            let path = folder.join(name).with_extension("json");
            if env::var_os("UPDATE_BINDINGS").is_some() {
                fs::write(&path, &sample).unwrap();
            }
            // Git may check out the file with CRLF line endings on Windows.
            let checked_in = fs::read_to_string(&path).unwrap_or_default();
            assert!(
                checked_in.replace("\r\n", "\n") == sample,
                "{name}.json is stale; run `pnpm bindings`"
            );
        }
    }
}
