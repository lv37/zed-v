use std::fs;
use zed_extension_api::{self as zed, CodeLabel, CodeLabelSpan, LanguageServerId, Result};

#[derive(Default)]
struct VExtension {
    current_version: String,
    cached_binary_path: Option<String>,
}

fn is_file(path: &str) -> bool {
    fs::metadata(path).is_ok_and(|s| s.is_file())
}

fn asset_name() -> String {
    let (os, arch) = zed::current_platform();
    let (os, ext) = match os {
        zed::Os::Mac => ("darwin", ""),
        zed::Os::Linux => ("linux", ""),
        zed::Os::Windows => ("windows", ".exe"),
    };
    let arch = match arch {
        zed::Architecture::Aarch64 => "arm64",
        zed::Architecture::X86 => "x86",
        zed::Architecture::X8664 => "x86_64",
    };
    format!("vls-{os}-{arch}{ext}")
}

impl VExtension {
    fn download_latest(&mut self, id: &LanguageServerId, asset_name: &str) -> Result<()> {
        use zed::LanguageServerInstallationStatus as Status;
        zed::set_language_server_installation_status(id, &Status::CheckingForUpdate);

        let release = zed::latest_github_release(
            "lv37/vls",
            zed::GithubReleaseOptions {
                require_assets: true,
                pre_release: false,
            },
        )?;
        let asset = release
            .assets
            .iter()
            .find(|a| a.name == asset_name)
            .ok_or_else(|| format!("no asset found matching {asset_name:?}"))?;

        if self.current_version != asset.download_url || !is_file(asset_name) {
            zed::set_language_server_installation_status(id, &Status::Downloading);
            let tmp = format!("{asset_name}.tmp");
            if let Err(e) = zed::download_file(
                &asset.download_url,
                &tmp,
                zed::DownloadedFileType::Uncompressed,
            )
            .map_err(|e| format!("failed to download file: {e}"))
            .and_then(|()| zed::make_file_executable(&tmp))
            .and_then(|()| fs::rename(&tmp, asset_name).map_err(|e| e.to_string()))
            {
                let _ = fs::remove_file(&tmp);
                return Err(e);
            }

            if let Ok(entries) = fs::read_dir(".") {
                for e in entries
                    .flatten()
                    .filter(|e| e.file_name().to_str() != Some(asset_name))
                {
                    let p = e.path();
                    let _ = if p.is_dir() {
                        fs::remove_dir_all(p)
                    } else {
                        fs::remove_file(p)
                    };
                }
            }
        }

        self.current_version.clone_from(&asset.download_url);
        Ok(())
    }

    fn binary_path(&mut self, id: &LanguageServerId, worktree: &zed::Worktree) -> Result<String> {
        if let Some(p) = self.cached_binary_path.as_ref().filter(|p| is_file(p)) {
            return Ok(p.clone());
        }
        let asset = asset_name();
        if let Err(err) = self.download_latest(id, &asset) {
            if !is_file(&asset) {
                return worktree.which("vls").ok_or(err);
            }
        }
        self.cached_binary_path = Some(asset.clone());
        Ok(asset)
    }
}

impl zed::Extension for VExtension {
    fn new() -> Self {
        Self::default()
    }

    fn language_server_command(
        &mut self,
        id: &LanguageServerId,
        worktree: &zed::Worktree,
    ) -> Result<zed::Command> {
        Ok(zed::Command {
            command: self.binary_path(id, worktree)?,
            args: vec![],
            env: vec![],
        })
    }

    fn label_for_completion(
        &self,
        _: &LanguageServerId,
        c: zed::lsp::Completion,
    ) -> Option<CodeLabel> {
        use zed::lsp::CompletionKind as K;
        let hl = match c.kind {
            Some(K::Struct | K::Interface) => "type",
            Some(K::Function | K::Method) => "function",
            _ => "identifier",
        };
        let mut spans = vec![CodeLabelSpan::literal(c.label.clone(), Some(hl.into()))];
        if let Some(d) = c.detail.filter(|d| !d.is_empty()) {
            spans.push(CodeLabelSpan::literal(format!(" {d}"), Some("type".into())));
        }
        Some(CodeLabel {
            spans,
            filter_range: (0..c.label.len()).into(),
            code: c.label,
        })
    }
}

zed::register_extension!(VExtension);
