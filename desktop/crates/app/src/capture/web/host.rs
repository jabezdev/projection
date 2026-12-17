use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::Arc;

#[cfg(windows)]
use tauri::Manager;
use tauri::{WebviewUrl, WebviewWindow, WebviewWindowBuilder};

pub trait Page: Send + Sync {
    fn press(&self, key: &str);
    fn reload(&self);
}

pub trait Host: Send + Sync {
    fn open(&self, title: &str, url: &str, size: (u32, u32)) -> anyhow::Result<Arc<dyn Page>>;
}

pub struct TauriHost {
    app: tauri::AppHandle,
    next: AtomicU32,
}

impl TauriHost {
    pub fn new(app: tauri::AppHandle) -> Self {
        Self { app, next: AtomicU32::new(1) }
    }
}

struct Window(WebviewWindow);

impl Drop for Window {
    fn drop(&mut self) {
        let _ = self.0.destroy();
    }
}

pub fn press_script(key: &str) -> Option<String> {
    let (code, key_code) = match key {
        "next" => ("ArrowRight", 39),
        "previous" => ("ArrowLeft", 37),
        "space" => ("Space", 32),
        _ => return None,
    };
    let name = if code == "Space" { " " } else { code };
    Some(format!(
        "(()=>{{const t=document.activeElement||document.body;for(const type of ['keydown','keyup']){{const e=new KeyboardEvent(type,{{key:'{name}',code:'{code}',bubbles:true,cancelable:true}});Object.defineProperty(e,'keyCode',{{get:()=>{key_code}}});Object.defineProperty(e,'which',{{get:()=>{key_code}}});t.dispatchEvent(e);document.dispatchEvent(e);}}}})()"
    ))
}

impl Page for Window {
    fn press(&self, key: &str) {
        if let Some(script) = press_script(key) {
            let _ = self.0.eval(script);
        }
    }

    fn reload(&self) {
        let _ = self.0.eval("location.reload()");
    }
}

impl Host for TauriHost {
    fn open(&self, title: &str, url: &str, (width, height): (u32, u32)) -> anyhow::Result<Arc<dyn Page>> {
        let label = format!("web-source-{}", self.next.fetch_add(1, Ordering::Relaxed));
        let address: tauri::Url = url.parse()?;
        let builder = WebviewWindowBuilder::new(&self.app, &label, WebviewUrl::External(address))
            .title(title)
            .inner_size(width as f64, height as f64)
            .position(-20000.0, -20000.0)
            .decorations(false)
            .resizable(false)
            .skip_taskbar(true)
            .focused(false)
            .shadow(false)
            .devtools(false);
        #[cfg(windows)]
        let builder = builder
            .data_directory(self.app.path().app_local_data_dir()?.join("web-source"))
            .additional_browser_args("--autoplay-policy=no-user-gesture-required --disable-features=CalculateNativeWinOcclusion,msWebOOUI,msPdfOOUI --disable-backgrounding-occluded-windows --disable-renderer-backgrounding --disable-background-timer-throttling");
        let window = builder.build()?;
        window.set_size(tauri::PhysicalSize::new(width, height))?;
        Ok(Arc::new(Window(window)))
    }
}
