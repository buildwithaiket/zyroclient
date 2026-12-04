//! Parsing of Minecraft `version.json` files.
//!
//! The Java launcher located JSON fields with hand-rolled string searches
//! (`content.indexOf("\"mainClass\"")`), which matched keys inside string
//! values or unrelated objects and broke on reordering. Here the JSON is
//! parsed properly with serde and all fields are read structurally.

use std::collections::BTreeMap;
use std::path::Path;
use std::process::Command;
use std::sync::OnceLock;

use anyhow::{Context, Result};
use serde::Deserialize;

/// The subset of version.json Zyro Client needs to launch the game.
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct VersionJson {
    /// Vanilla main class fallback for old formats.
    #[serde(default)]
    pub main_class: Option<String>,

    /// The underlying vanilla version (Fabric/Forge reference it).
    #[serde(default)]
    pub jar: Option<String>,

    /// Parent version id for the vanilla-launcher merge (`inheritsFrom`).
    #[serde(default)]
    pub inherits_from: Option<String>,

    /// Asset index id for older formats (`"assets": "5"`).
    #[serde(default)]
    pub assets: Option<String>,

    /// Asset index id for newer formats (`"assetIndex": {"id": "5"}`).
    #[serde(default)]
    pub asset_index: Option<AssetIndex>,

    /// Required Java major version.
    #[serde(default)]
    pub java_version: Option<JavaVersion>,

    /// Library list (Maven coordinates).
    #[serde(default)]
    pub libraries: Vec<LibraryEntry>,

    /// Optional `arguments` block (vanilla/NeoForge profiles): extra JVM
    /// and game arguments the profile wants on the command line.
    #[serde(default)]
    pub arguments: Option<Arguments>,
}

/// The `arguments` block of a version json.
#[derive(Debug, Clone, Deserialize)]
pub struct Arguments {
    #[serde(default)]
    pub game: Vec<serde_json::Value>,
    #[serde(default)]
    pub jvm: Vec<serde_json::Value>,
}

impl Arguments {
    /// Plain string entries of a list. Rule-conditioned objects and
    /// unresolved `${...}` placeholders are skipped: the launcher passes
    /// its own account/window/server args, and placeholders would leak.
    pub fn strings<'a>(entries: &'a [serde_json::Value]) -> Vec<&'a str> {
        entries
            .iter()
            .filter_map(|v| v.as_str())
            .filter(|s| !s.contains("${"))
            .collect()
    }

    pub fn game_strings(&self) -> Vec<&str> {
        Self::strings(&self.game)
    }

    pub fn jvm_strings(&self) -> Vec<&str> {
        Self::strings(&self.jvm)
    }
}

#[derive(Debug, Clone, Deserialize)]
pub struct AssetIndex {
    pub id: String,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct JavaVersion {
    #[serde(default)]
    pub major_version: Option<u32>,
    /// Runtime component name (e.g. "java-runtime-gamma") — kept for
    /// diagnostics, not used for launch decisions.
    #[serde(default)]
    #[allow(dead_code)]
    pub component: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct LibraryEntry {
    pub name: String,

    /// Maven repository base declared by modloader profiles
    /// (`https://maven.fabricmc.net/`); empty in vanilla jsons.
    #[serde(default)]
    pub url: String,

    /// SHA-1 declared next to `url` (some profiles carry it).
    #[serde(default)]
    pub sha1: String,

    /// Vanilla-style per-artifact download info.
    #[serde(default)]
    pub downloads: Option<LibraryDownloads>,

    /// Vanilla `natives` map: OS -> classifier name, with `${arch}`
    /// placeholders (`{"windows": "natives-windows-${arch}"}`).
    #[serde(default)]
    pub natives: Option<BTreeMap<String, String>>,

    /// Mojang's ordered allow/disallow rules for the current platform.
    #[serde(default)]
    pub rules: Vec<LibraryRule>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct LibraryRule {
    pub action: String,
    #[serde(default)]
    pub os: Option<LibraryRuleOs>,
}

#[derive(Debug, Clone, Deserialize, Default)]
pub struct LibraryRuleOs {
    #[serde(default)]
    pub name: Option<String>,
    #[serde(default)]
    pub arch: Option<String>,
    #[serde(default)]
    pub version: Option<String>,
}

/// Vanilla `downloads` block of a library entry.
#[derive(Debug, Clone, Deserialize, Default)]
pub struct LibraryDownloads {
    #[serde(default)]
    pub artifact: Option<LibraryArtifact>,
    /// Per-classifier artifacts (natives jars of old-style entries).
    #[serde(default)]
    pub classifiers: BTreeMap<String, LibraryArtifact>,
}

/// Vanilla `downloads.artifact` block: main jar URL and checksum.
#[derive(Debug, Clone, Deserialize, Default)]
pub struct LibraryArtifact {
    #[serde(default)]
    pub url: String,
    #[serde(default)]
    pub sha1: String,
}

impl LibraryEntry {
    /// Whether the ordered Mojang rules allow this library on the current OS.
    pub fn is_allowed_on_current_os(&self) -> bool {
        self.is_allowed_for(
            current_os_name(),
            std::env::consts::ARCH,
            current_os_version().as_deref(),
        )
    }

    fn is_allowed_for(&self, os_name: &str, arch: &str, os_version: Option<&str>) -> bool {
        if self.rules.is_empty() {
            return true;
        }
        let mut allowed = false;
        for rule in &self.rules {
            let matches = rule.os.as_ref().is_none_or(|os| {
                if os.name.as_deref().is_some_and(|name| name != os_name) {
                    return false;
                }
                if os.arch.as_deref().is_some_and(|required| match required {
                    "x86" => arch != "x86",
                    "arm64" => arch != "aarch64",
                    _ => required != arch,
                }) {
                    return false;
                }
                if let (Some(pattern), Some(version)) = (os.version.as_deref(), os_version) {
                    if !os_version_prefix_matches(pattern, version) {
                        return false;
                    }
                }
                true
            });
            if matches {
                allowed = rule.action == "allow";
            }
        }
        allowed
    }

    /// `(url, sha1)` of the main artifact from the vanilla-style
    /// `downloads.artifact` block, when present.
    pub fn artifact_download(&self) -> Option<(&str, &str)> {
        let artifact = self.downloads.as_ref()?.artifact.as_ref()?;
        Some((artifact.url.as_str(), artifact.sha1.as_str()))
    }

    /// The natives classifier for a vanilla-json OS key (`windows`, `osx`,
    /// `linux`): the declared `natives[os]` name with `${arch}` resolved.
    pub fn natives_classifier(&self, os: &str) -> Option<String> {
        let classifier = self.natives.as_ref()?.get(os)?;
        Some(classifier.replace("${arch}", "64"))
    }
}

fn current_os_name() -> &'static str {
    if cfg!(target_os = "windows") {
        "windows"
    } else if cfg!(target_os = "macos") {
        "osx"
    } else {
        "linux"
    }
}

fn current_os_version() -> Option<String> {
    static VERSION: OnceLock<Option<String>> = OnceLock::new();
    VERSION.get_or_init(detect_current_os_version).clone()
}

fn detect_current_os_version() -> Option<String> {
    #[cfg(target_os = "windows")]
    {
        let output = Command::new("cmd").args(["/C", "ver"]).output().ok()?;
        let text = String::from_utf8_lossy(&output.stdout);
        let start = text.find("Version ")? + "Version ".len();
        let version: String = text[start..]
            .chars()
            .take_while(|c| c.is_ascii_digit() || *c == '.')
            .collect();
        return (!version.is_empty()).then_some(version);
    }
    #[cfg(target_os = "macos")]
    {
        let output = Command::new("sw_vers").arg("-productVersion").output().ok()?;
        return String::from_utf8(output.stdout).ok().map(|v| v.trim().to_string());
    }
    #[cfg(target_os = "linux")]
    {
        let output = Command::new("uname").arg("-r").output().ok()?;
        return String::from_utf8(output.stdout).ok().map(|v| v.trim().to_string());
    }
    #[cfg(not(any(target_os = "windows", target_os = "macos", target_os = "linux")))]
    {
        None
    }
}

fn os_version_prefix_matches(pattern: &str, version: &str) -> bool {
    // Mojang's platform rules use simple anchored regexes most often. Match
    // their literal prefix while stopping at the first regex operator.
    let pattern = pattern.strip_prefix('^').unwrap_or(pattern);
    let mut chars = pattern.chars().peekable();
    let mut prefix = String::new();
    while let Some(ch) = chars.next() {
        if ch == '\\' {
            if chars.peek() == Some(&'.') {
                chars.next();
                prefix.push('.');
                continue;
            }
            break;
        }
        if matches!(ch, '.' | '+' | '*' | '?' | '[' | '(' | '{' | '|' | '

impl VersionJson {
    /// Load and parse a version.json file.
    pub fn load(path: &Path) -> Result<Self> {
        let text = std::fs::read_to_string(path)
            .with_context(|| format!("failed to read {}", path.display()))?;
        serde_json::from_str(&text).with_context(|| format!("failed to parse {}", path.display()))
    }

    /// The main class: from the JSON, else the vanilla fallback.
    pub fn main_class(&self) -> &str {
        self.main_class
            .as_deref()
            .unwrap_or("net.minecraft.client.main.Main")
    }

    /// The asset index id: `assetIndex.id`, else `assets`, else the version name.
    pub fn asset_index_id<'a>(&'a self, version_name: &'a str) -> &'a str {
        if let Some(idx) = &self.asset_index {
            &idx.id
        } else if let Some(assets) = &self.assets {
            assets
        } else {
            version_name
        }
    }

    /// Required Java major version, if declared.
    pub fn required_java_major(&self) -> Option<u32> {
        self.java_version.as_ref().and_then(|j| j.major_version)
    }

    /// Whether the version references LWJGL 3 (affects classpath conflicts).
    pub fn uses_lwjgl3(&self) -> bool {
        self.libraries.iter().any(|lib| {
            lib.name.starts_with("org.lwjgl:lwjgl-glfw")
                || lib.name.starts_with("org.lwjgl:lwjgl:3.")
        })
    }

    /// Resolve the `jar` reference (vanilla version the modloader builds upon).
    pub fn jar_reference(&self) -> Option<&str> {
        self.jar.as_deref()
    }

    /// The parent version this json builds upon: `inheritsFrom` when
    /// declared, else the `jar` reference.
    pub fn parent_id(&self) -> Option<&str> {
        self.inherits_from
            .as_deref()
            .filter(|s| !s.is_empty())
            .or_else(|| self.jar.as_deref())
    }
}

/// Resolve a Maven coordinate (`group:artifact:version[:classifier]`) to a
/// jar path under the libraries directory.
pub fn maven_coordinate_to_path(
    libraries_dir: &Path,
    coordinate: &str,
) -> Option<std::path::PathBuf> {
    let parts: Vec<&str> = coordinate.split(':').collect();
    if parts.len() < 3 {
        return None;
    }
    let group_path = parts[0].replace('.', "/");
    let artifact = parts[1];
    let version = parts[2];
    let mut file_name = format!("{artifact}-{version}");
    if let Some(classifier) = parts.get(3) {
        if !classifier.is_empty() {
            file_name.push('-');
            file_name.push_str(classifier);
        }
    }
    file_name.push_str(".jar");
    let path = libraries_dir
        .join(group_path)
        .join(artifact)
        .join(version)
        .join(file_name);
    if path.is_file() {
        Some(path)
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    #[test]
    fn applies_ordered_library_os_rules() {
        let library: LibraryEntry = serde_json::from_str(
            r#"{
                "name": "example:library:1.0",
                "rules": [
                    {"action": "allow"},
                    {"action": "disallow", "os": {"name": "osx"}}
                ]
            }"#,
        )
        .unwrap();
        assert!(library.is_allowed_for("windows", "x86_64", Some("10.0.19045")));
        assert!(library.is_allowed_for("linux", "x86_64", Some("6.8.0")));
        assert!(!library.is_allowed_for("osx", "aarch64", Some("14.0")));

        let architecture_limited: LibraryEntry = serde_json::from_str(
            r#"{
                "name": "example:library:1.0",
                "rules": [{"action": "allow", "os": {"name": "windows", "arch": "x86"}}]
            }"#,
        )
        .unwrap();
        assert!(!architecture_limited.is_allowed_for("windows", "x86_64", None));
        assert!(architecture_limited.is_allowed_for("windows", "x86", None));
    }

    #[test]
    fn matches_common_os_version_prefix_rules() {
        assert!(os_version_prefix_matches(r"^10\.", "10.0.19045"));
        assert!(!os_version_prefix_matches(r"^10\.6\.", "10.0.19045"));
        assert!(os_version_prefix_matches(r"^10\.6\.", "10.6.8"));
    }

    #[test]
    fn parses_vanilla_style_json() {
        let tmp = std::env::temp_dir().join(format!("rl-json-vanilla-{}", std::process::id()));
        fs::create_dir_all(&tmp).unwrap();
        let path = tmp.join("1.20.1.json");
        fs::write(
            &path,
            r#"{
                "id": "1.20.1",
                "mainClass": "net.minecraft.client.main.Main",
                "assets": "5",
                "javaVersion": {"component": "java-runtime-gamma", "majorVersion": 17},
                "libraries": [{"name": "com.google.gson:gson:2.10.1"}]
            }"#,
        )
        .unwrap();

        let json = VersionJson::load(&path).unwrap();
        assert_eq!(json.main_class(), "net.minecraft.client.main.Main");
        assert_eq!(json.asset_index_id("1.20.1"), "5");
        assert_eq!(json.required_java_major(), Some(17));
        assert!(!json.uses_lwjgl3());

        let _ = fs::remove_dir_all(&tmp);
    }

    #[test]
    fn parses_fabric_style_json_with_asset_index_object() {
        let tmp = std::env::temp_dir().join(format!("rl-json-fabric-{}", std::process::id()));
        fs::create_dir_all(&tmp).unwrap();
        let path = tmp.join("fabric.json");
        fs::write(
            &path,
            r#"{
                "id": "fabric-1.20.1",
                "inheritsFrom": "1.20.1",
                "mainClass": "net.fabricmc.loader.impl.launch.knot.KnotClient",
                "jar": "1.20.1",
                "assetIndex": {"id": "5", "totalSize": 100, "url": "https://example"},
                "javaVersion": {"majorVersion": 17},
                "libraries": [
                    {"name": "net.fabricmc:fabric-loader:0.15.0",
                     "url": "https://maven.fabricmc.net/"},
                    {"name": "org.lwjgl:lwjgl-glfw:3.3.2"}
                ]
            }"#,
        )
        .unwrap();

        let json = VersionJson::load(&path).unwrap();
        assert_eq!(
            json.main_class(),
            "net.fabricmc.loader.impl.launch.knot.KnotClient"
        );
        assert_eq!(json.jar_reference(), Some("1.20.1"));
        assert_eq!(json.parent_id(), Some("1.20.1"));
        assert_eq!(json.asset_index_id("fabric-1.20.1"), "5");
        assert_eq!(json.required_java_major(), Some(17));
        assert!(json.uses_lwjgl3());
        assert_eq!(json.libraries[0].url, "https://maven.fabricmc.net/");
        assert_eq!(json.libraries[1].url, "");

        let _ = fs::remove_dir_all(&tmp);
    }

    #[test]
    fn vanilla_library_artifact_downloads_parse() {
        let json: VersionJson = serde_json::from_str(
            r#"{"libraries": [{"name": "com.google.gson:gson:2.10.1",
                "downloads": {"artifact": {
                    "url": "https://libraries.minecraft.net/com/google/gson/gson/2.10.1/gson-2.10.1.jar",
                    "sha1": "abc123"}}}]}"#,
        )
        .unwrap();
        let lib = &json.libraries[0];
        assert_eq!(
            lib.artifact_download(),
            Some((
                "https://libraries.minecraft.net/com/google/gson/gson/2.10.1/gson-2.10.1.jar",
                "abc123"
            ))
        );
        assert_eq!(lib.url, "");
        let bare: VersionJson =
            serde_json::from_str(r#"{"libraries": [{"name": "a:b:1"}]}"#).unwrap();
        assert_eq!(bare.libraries[0].artifact_download(), None);
    }

    #[test]
    fn vanilla_natives_classifiers_parse() {
        let json: VersionJson = serde_json::from_str(
            r#"{"libraries": [{"name": "tv.twitch:twitch-external-platform:4.5",
                "natives": {"windows": "natives-windows-${arch}"},
                "downloads": {"classifiers": {
                    "natives-windows-64": {
                        "url": "https://libraries.minecraft.net/tw/natives-windows-64.jar",
                        "sha1": "cafe"}}}}]}"#,
        )
        .unwrap();
        let lib = &json.libraries[0];
        assert_eq!(
            lib.natives_classifier("windows").as_deref(),
            Some("natives-windows-64")
        );
        assert_eq!(lib.natives_classifier("linux"), None);
        let classifier = lib
            .downloads
            .as_ref()
            .unwrap()
            .classifiers
            .get("natives-windows-64")
            .unwrap();
        assert_eq!(classifier.sha1, "cafe");
    }

    #[test]
    fn main_class_falls_back_to_vanilla() {
        let json: VersionJson = serde_json::from_str("{}").unwrap();
        assert_eq!(json.main_class(), "net.minecraft.client.main.Main");
        assert_eq!(json.asset_index_id("1.7.10"), "1.7.10");
        assert_eq!(json.required_java_major(), None);
    }

    #[test]
    fn maven_coordinates_resolve_to_existing_jars() {
        let tmp = std::env::temp_dir().join(format!("rl-maven-{}", std::process::id()));
        let libs = tmp.join("libraries");
        let jar = libs.join("net/fabricmc/fabric-loader/0.15.0/fabric-loader-0.15.0.jar");
        fs::create_dir_all(jar.parent().unwrap()).unwrap();
        fs::write(&jar, b"PK").unwrap();

        assert_eq!(
            maven_coordinate_to_path(&libs, "net.fabricmc:fabric-loader:0.15.0"),
            Some(jar)
        );
        assert_eq!(
            maven_coordinate_to_path(&libs, "net.fabricmc:fabric-loader:9.9.9"),
            None
        );
        assert_eq!(maven_coordinate_to_path(&libs, "not-a-coordinate"), None);

        let _ = fs::remove_dir_all(&tmp);
    }
}
) {
            break;
        }
        prefix.push(ch);
    }
    prefix.is_empty() || version.starts_with(&prefix)
}

impl VersionJson {
    /// Load and parse a version.json file.
    pub fn load(path: &Path) -> Result<Self> {
        let text = std::fs::read_to_string(path)
            .with_context(|| format!("failed to read {}", path.display()))?;
        serde_json::from_str(&text).with_context(|| format!("failed to parse {}", path.display()))
    }

    /// The main class: from the JSON, else the vanilla fallback.
    pub fn main_class(&self) -> &str {
        self.main_class
            .as_deref()
            .unwrap_or("net.minecraft.client.main.Main")
    }

    /// The asset index id: `assetIndex.id`, else `assets`, else the version name.
    pub fn asset_index_id<'a>(&'a self, version_name: &'a str) -> &'a str {
        if let Some(idx) = &self.asset_index {
            &idx.id
        } else if let Some(assets) = &self.assets {
            assets
        } else {
            version_name
        }
    }

    /// Required Java major version, if declared.
    pub fn required_java_major(&self) -> Option<u32> {
        self.java_version.as_ref().and_then(|j| j.major_version)
    }

    /// Whether the version references LWJGL 3 (affects classpath conflicts).
    pub fn uses_lwjgl3(&self) -> bool {
        self.libraries.iter().any(|lib| {
            lib.name.starts_with("org.lwjgl:lwjgl-glfw")
                || lib.name.starts_with("org.lwjgl:lwjgl:3.")
        })
    }

    /// Resolve the `jar` reference (vanilla version the modloader builds upon).
    pub fn jar_reference(&self) -> Option<&str> {
        self.jar.as_deref()
    }

    /// The parent version this json builds upon: `inheritsFrom` when
    /// declared, else the `jar` reference.
    pub fn parent_id(&self) -> Option<&str> {
        self.inherits_from
            .as_deref()
            .filter(|s| !s.is_empty())
            .or_else(|| self.jar.as_deref())
    }
}

/// Resolve a Maven coordinate (`group:artifact:version[:classifier]`) to a
/// jar path under the libraries directory.
pub fn maven_coordinate_to_path(
    libraries_dir: &Path,
    coordinate: &str,
) -> Option<std::path::PathBuf> {
    let parts: Vec<&str> = coordinate.split(':').collect();
    if parts.len() < 3 {
        return None;
    }
    let group_path = parts[0].replace('.', "/");
    let artifact = parts[1];
    let version = parts[2];
    let mut file_name = format!("{artifact}-{version}");
    if let Some(classifier) = parts.get(3) {
        if !classifier.is_empty() {
            file_name.push('-');
            file_name.push_str(classifier);
        }
    }
    file_name.push_str(".jar");
    let path = libraries_dir
        .join(group_path)
        .join(artifact)
        .join(version)
        .join(file_name);
    if path.is_file() {
        Some(path)
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    #[test]
    fn applies_ordered_library_os_rules() {
        let library: LibraryEntry = serde_json::from_str(
            r#"{
                "name": "example:library:1.0",
                "rules": [
                    {"action": "allow"},
                    {"action": "disallow", "os": {"name": "osx"}}
                ]
            }"#,
        )
        .unwrap();
        assert!(library.is_allowed_for("windows", "x86_64", Some("10.0.19045")));
        assert!(library.is_allowed_for("linux", "x86_64", Some("6.8.0")));
        assert!(!library.is_allowed_for("osx", "aarch64", Some("14.0")));

        let architecture_limited: LibraryEntry = serde_json::from_str(
            r#"{
                "name": "example:library:1.0",
                "rules": [{"action": "allow", "os": {"name": "windows", "arch": "x86"}}]
            }"#,
        )
        .unwrap();
        assert!(!architecture_limited.is_allowed_for("windows", "x86_64", None));
        assert!(architecture_limited.is_allowed_for("windows", "x86", None));
    }

    #[test]
    fn matches_common_os_version_prefix_rules() {
        assert!(os_version_prefix_matches(r"^10\.", "10.0.19045"));
        assert!(!os_version_prefix_matches(r"^10\.6\.", "10.0.19045"));
        assert!(os_version_prefix_matches(r"^10\.6\.", "10.6.8"));
    }

    #[test]
    fn parses_vanilla_style_json() {
        let tmp = std::env::temp_dir().join(format!("rl-json-vanilla-{}", std::process::id()));
        fs::create_dir_all(&tmp).unwrap();
        let path = tmp.join("1.20.1.json");
        fs::write(
            &path,
            r#"{
                "id": "1.20.1",
                "mainClass": "net.minecraft.client.main.Main",
                "assets": "5",
                "javaVersion": {"component": "java-runtime-gamma", "majorVersion": 17},
                "libraries": [{"name": "com.google.gson:gson:2.10.1"}]
            }"#,
        )
        .unwrap();

        let json = VersionJson::load(&path).unwrap();
        assert_eq!(json.main_class(), "net.minecraft.client.main.Main");
        assert_eq!(json.asset_index_id("1.20.1"), "5");
        assert_eq!(json.required_java_major(), Some(17));
        assert!(!json.uses_lwjgl3());

        let _ = fs::remove_dir_all(&tmp);
    }

    #[test]
    fn parses_fabric_style_json_with_asset_index_object() {
        let tmp = std::env::temp_dir().join(format!("rl-json-fabric-{}", std::process::id()));
        fs::create_dir_all(&tmp).unwrap();
        let path = tmp.join("fabric.json");
        fs::write(
            &path,
            r#"{
                "id": "fabric-1.20.1",
                "inheritsFrom": "1.20.1",
                "mainClass": "net.fabricmc.loader.impl.launch.knot.KnotClient",
                "jar": "1.20.1",
                "assetIndex": {"id": "5", "totalSize": 100, "url": "https://example"},
                "javaVersion": {"majorVersion": 17},
                "libraries": [
                    {"name": "net.fabricmc:fabric-loader:0.15.0",
                     "url": "https://maven.fabricmc.net/"},
                    {"name": "org.lwjgl:lwjgl-glfw:3.3.2"}
                ]
            }"#,
        )
        .unwrap();

        let json = VersionJson::load(&path).unwrap();
        assert_eq!(
            json.main_class(),
            "net.fabricmc.loader.impl.launch.knot.KnotClient"
        );
        assert_eq!(json.jar_reference(), Some("1.20.1"));
        assert_eq!(json.parent_id(), Some("1.20.1"));
        assert_eq!(json.asset_index_id("fabric-1.20.1"), "5");
        assert_eq!(json.required_java_major(), Some(17));
        assert!(json.uses_lwjgl3());
        assert_eq!(json.libraries[0].url, "https://maven.fabricmc.net/");
        assert_eq!(json.libraries[1].url, "");

        let _ = fs::remove_dir_all(&tmp);
    }

    #[test]
    fn vanilla_library_artifact_downloads_parse() {
        let json: VersionJson = serde_json::from_str(
            r#"{"libraries": [{"name": "com.google.gson:gson:2.10.1",
                "downloads": {"artifact": {
                    "url": "https://libraries.minecraft.net/com/google/gson/gson/2.10.1/gson-2.10.1.jar",
                    "sha1": "abc123"}}}]}"#,
        )
        .unwrap();
        let lib = &json.libraries[0];
        assert_eq!(
            lib.artifact_download(),
            Some((
                "https://libraries.minecraft.net/com/google/gson/gson/2.10.1/gson-2.10.1.jar",
                "abc123"
            ))
        );
        assert_eq!(lib.url, "");
        let bare: VersionJson =
            serde_json::from_str(r#"{"libraries": [{"name": "a:b:1"}]}"#).unwrap();
        assert_eq!(bare.libraries[0].artifact_download(), None);
    }

    #[test]
    fn vanilla_natives_classifiers_parse() {
        let json: VersionJson = serde_json::from_str(
            r#"{"libraries": [{"name": "tv.twitch:twitch-external-platform:4.5",
                "natives": {"windows": "natives-windows-${arch}"},
                "downloads": {"classifiers": {
                    "natives-windows-64": {
                        "url": "https://libraries.minecraft.net/tw/natives-windows-64.jar",
                        "sha1": "cafe"}}}}]}"#,
        )
        .unwrap();
        let lib = &json.libraries[0];
        assert_eq!(
            lib.natives_classifier("windows").as_deref(),
            Some("natives-windows-64")
        );
        assert_eq!(lib.natives_classifier("linux"), None);
        let classifier = lib
            .downloads
            .as_ref()
            .unwrap()
            .classifiers
            .get("natives-windows-64")
            .unwrap();
        assert_eq!(classifier.sha1, "cafe");
    }

    #[test]
    fn main_class_falls_back_to_vanilla() {
        let json: VersionJson = serde_json::from_str("{}").unwrap();
        assert_eq!(json.main_class(), "net.minecraft.client.main.Main");
        assert_eq!(json.asset_index_id("1.7.10"), "1.7.10");
        assert_eq!(json.required_java_major(), None);
    }

    #[test]
    fn maven_coordinates_resolve_to_existing_jars() {
        let tmp = std::env::temp_dir().join(format!("rl-maven-{}", std::process::id()));
        let libs = tmp.join("libraries");
        let jar = libs.join("net/fabricmc/fabric-loader/0.15.0/fabric-loader-0.15.0.jar");
        fs::create_dir_all(jar.parent().unwrap()).unwrap();
        fs::write(&jar, b"PK").unwrap();

        assert_eq!(
            maven_coordinate_to_path(&libs, "net.fabricmc:fabric-loader:0.15.0"),
            Some(jar)
        );
        assert_eq!(
            maven_coordinate_to_path(&libs, "net.fabricmc:fabric-loader:9.9.9"),
            None
        );
        assert_eq!(maven_coordinate_to_path(&libs, "not-a-coordinate"), None);

        let _ = fs::remove_dir_all(&tmp);
    }
}
