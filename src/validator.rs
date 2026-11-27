use std::path::{Path, PathBuf};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DumpValidationReport {
    pub is_valid: bool,
    pub title_id: Option<String>,
    pub display_name: Option<String>,
    pub executable_name: Option<String>,
    pub executable_path: Option<String>,
    pub companion_dlls_count: usize,
    pub has_manifest: bool,
    pub missing_items: Vec<String>,
    pub status_message: String,
}

pub fn validate_dump_directory(dir: &Path) -> DumpValidationReport {
    if !dir.exists() || !dir.is_dir() {
        return DumpValidationReport {
            is_valid: false,
            title_id: None,
            display_name: None,
            executable_name: None,
            executable_path: None,
            companion_dlls_count: 0,
            has_manifest: false,
            missing_items: vec!["El directorio seleccionado no existe o no es una carpeta válida.".into()],
            status_message: "Directorio no encontrado".into(),
        };
    }

    let manifest_path = dir.join("MicrosoftGame.config");
    let has_manifest = manifest_path.exists();

    let mut title_id = None;
    let mut display_name = None;
    let mut configured_exe = None;

    if has_manifest {
        if let Ok(content) = std::fs::read_to_string(&manifest_path) {
            // Simple parsing of XML attributes
            title_id = extract_xml_tag_or_attr(&content, "TitleId");
            display_name = extract_xml_tag_or_attr(&content, "DisplayName");
            configured_exe = extract_xml_tag_or_attr(&content, "Executable");
        }
    }

    // Locate executable
    let mut exe_path: Option<PathBuf> = None;
    if let Some(ref name) = configured_exe {
        let p = dir.join(name);
        if p.exists() {
            exe_path = Some(p);
        }
    }

    // Fallback: search any .exe in the root
    if exe_path.is_none() {
        if let Ok(entries) = std::fs::read_dir(dir) {
            for entry in entries.flatten() {
                let p = entry.path();
                if p.is_file() && p.extension().map(|e| e.eq_ignore_ascii_case("exe")).unwrap_or(false) {
                    if exe_path.is_none() || p.file_name().unwrap_or_default().to_string_lossy().to_ascii_lowercase().contains("gta") {
                        exe_path = Some(p);
                    }
                }
            }
        }
    }

    // Count companion DLLs
    let mut companion_dlls_count = 0;
    if let Ok(entries) = std::fs::read_dir(dir) {
        for entry in entries.flatten() {
            let p = entry.path();
            if p.is_file() && p.extension().map(|e| e.eq_ignore_ascii_case("dll")).unwrap_or(false) {
                companion_dlls_count += 1;
            }
        }
    }

    let mut missing_items = Vec::new();
    if !has_manifest {
        missing_items.push("Falta el archivo de manifiesto 'MicrosoftGame.config' en la raíz.".into());
    }
    if exe_path.is_none() {
        missing_items.push("No se encontró ningún archivo ejecutable (.exe) de Xbox Series en la carpeta.".into());
    }

    let is_valid = exe_path.is_some() && has_manifest;
    let status_message = if is_valid {
        "Volcado descifrado válido y listo para ejecutar.".into()
    } else if exe_path.is_some() && !has_manifest {
        "Ejecutable encontrado, pero falta MicrosoftGame.config para identificar el paquete.".into()
    } else {
        "El directorio no contiene un volcado de juego de Xbox Series reconocible.".into()
    };

    let exe_name = exe_path.as_ref().and_then(|p| p.file_name().map(|n| n.to_string_lossy().to_string()));
    let exe_str = exe_path.map(|p| p.to_string_lossy().to_string());

    DumpValidationReport {
        is_valid,
        title_id,
        display_name,
        executable_name: exe_name,
        executable_path: exe_str,
        companion_dlls_count,
        has_manifest,
        missing_items,
        status_message,
    }
}

fn extract_xml_tag_or_attr(xml: &str, key: &str) -> Option<String> {
    // Check attribute format: Key="value"
    let attr_pattern = format!("{}=\"", key);
    if let Some(pos) = xml.find(&attr_pattern) {
        let rest = &xml[pos + attr_pattern.len()..];
        if let Some(end) = rest.find('"') {
            return Some(rest[..end].to_string());
        }
    }

    // Check tag format: <Key>value</Key>
    let tag_pattern = format!("<{}>", key);
    let close_tag = format!("</{}>", key);
    if let Some(pos) = xml.find(&tag_pattern) {
        let rest = &xml[pos + tag_pattern.len()..];
        if let Some(end) = rest.find(&close_tag) {
            return Some(rest[..end].trim().to_string());
        }
    }

    None
}
