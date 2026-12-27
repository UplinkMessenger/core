//! Which file services are available on the host, and the exact arguments to pass its file manager.
use crate::{calls, names, wire};

names! {
    pub enum FileExport { Unavailable, Browser, Android, Mac, Downloads }
}
wire! {
    pub struct FileSystemHost<'a> {
        pub client: &'a str,
        pub web: bool,
        pub mac: bool,
        pub standalone: bool,
        pub browser_files: bool,
    }
    pub struct FileServices {
        pub pick: bool,
        pub pictures: bool,
        pub photos: bool,
        pub drop: bool,
        pub open: bool,
        pub share: bool,
        pub reveal: bool,
        pub android: bool,
        pub saving: FileExport,
    }
    pub struct FileLaunch {
        pub program: String,
        pub args: Vec<String>,
    }
    pub struct FileOpener<'a> {
        pub windows: bool,
        pub linux: bool,
        pub explorer: &'a str,
        pub powershell: &'a str,
        pub uri: &'a str,
    }
}

fn launch(program: &str, args: &[&str]) -> FileLaunch {
    FileLaunch { program: program.into(), args: args.iter().map(|arg| (*arg).into()).collect() }
}

// Explorer treats a slash as a switch and commas outside quotes as separators.
// Only a comma without a space needs explicit quoting. Keep the full trusted
// executable paths supplied by the host. PowerShell recognizes curly quotes too.
fn explorer(host: &FileOpener<'_>, path: &str, reveal: bool) -> FileLaunch {
    let path = path.replace('/', "\\");
    let switch = "/select,";
    if !path.contains(',') || path.contains(' ') {
        return if reveal { launch(host.explorer, &[switch, &path]) } else { launch(host.explorer, &[&path]) };
    }
    let mut argument = String::new();
    if reveal {
        argument.push_str(switch);
    }
    argument.push('"');
    for ch in path.chars() {
        if matches!(ch, '\'' | '\u{2018}'..='\u{201b}') {
            argument.push(ch);
        }
        argument.push(ch);
    }
    argument.push('"');
    let command = format!("Start-Process '{}' -ArgumentList '{argument}'", host.explorer);
    launch(host.powershell, &["-NoProfile", "-NonInteractive", "-Command", &command])
}

calls! {
    now {
        pub fn files_services(host: FileSystemHost<'_>) -> FileServices {
            let desktop = host.client == "desktop";
            let android = host.client == "android";
            let photos = host.client == "iphone" && host.standalone;
            let browser = host.web && host.browser_files;
            let mac = !host.web && host.mac;
            let pick = desktop || android || browser;
            FileServices {
                pick, pictures: pick || photos, photos, drop: mac || browser, open: !host.web, share: android || mac,
                reveal: desktop, android,
                saving: if !pick { FileExport::Unavailable }
                    else if browser { FileExport::Browser }
                    else if android { FileExport::Android }
                    else if mac { FileExport::Mac }
                    else { FileExport::Downloads },
            }
        }
        /// A dot at the beginning of a filename doesn't introduce a suffix.
        pub fn files_export_name(name: &str, copy: i64) -> String {
            if copy <= 1 { return name.into() }
            let start = name.rfind('.').filter(|n| *n > 0).unwrap_or(name.len());
            format!("{} ({copy}){}", &name[..start], &name[start..])
        }
        pub fn files_launch(path: &str, reveal: bool, host: FileOpener<'_>) -> Vec<FileLaunch> {
            if host.windows {return vec![explorer(&host, path, reveal)]}
            if !reveal {return vec![launch(if host.linux {"xdg-open"} else {"open"}, &[path])]}
            if !host.linux {return vec![launch("open", &["-R",path])]}
            // A comma would split the URI in dbus-send's list.
            let uri = format!("array:string:{}",host.uri.replace(',',"%2C"));
            let folder = &path[..path.rfind('/').map_or(0,|i|i+1)];
            vec![
                launch("dbus-send", &["--session", "--print-reply", "--dest=org.freedesktop.FileManager1",
                    "--type=method_call", "/org/freedesktop/FileManager1", "org.freedesktop.FileManager1.ShowItems", &uri, "string:"]),
                launch("xdg-open", &[folder]),
            ]
        }
    }
}
