use windows::core::Interface;
use windows::Win32::Foundation::HMODULE;
use windows::Win32::Graphics::Direct3D::D3D_DRIVER_TYPE_UNKNOWN;
use windows::Win32::Graphics::Direct3D11::{
    D3D11CreateDevice, ID3D11Device, ID3D11DeviceContext, ID3D11Texture2D, D3D11_CPU_ACCESS_READ, D3D11_CREATE_DEVICE_BGRA_SUPPORT,
    D3D11_MAPPED_SUBRESOURCE, D3D11_MAP_READ, D3D11_SDK_VERSION, D3D11_TEXTURE2D_DESC, D3D11_USAGE_STAGING,
};
use windows::Win32::Graphics::Dxgi::{
    CreateDXGIFactory1, IDXGIFactory1, IDXGIOutput1, IDXGIOutputDuplication, IDXGIResource, DXGI_ERROR_ACCESS_LOST, DXGI_ERROR_WAIT_TIMEOUT,
    DXGI_OUTDUPL_FRAME_INFO,
};

use super::super::FrameSlot;

pub enum Problem {
    AccessLost,
    Failed(String),
}

pub struct Duplication {
    context: ID3D11DeviceContext,
    device: ID3D11Device,
    output: IDXGIOutputDuplication,
    staging: Option<(ID3D11Texture2D, (u32, u32))>,
}

unsafe impl Send for Duplication {}

impl Duplication {
    pub fn open(device: &str) -> anyhow::Result<Self> {
        unsafe {
            let factory: IDXGIFactory1 = CreateDXGIFactory1()?;
            let mut adapter_index = 0;
            while let Ok(adapter) = factory.EnumAdapters1(adapter_index) {
                adapter_index += 1;
                let mut output_index = 0;
                while let Ok(output) = adapter.EnumOutputs(output_index) {
                    output_index += 1;
                    let desc = output.GetDesc()?;
                    let name = String::from_utf16_lossy(&desc.DeviceName);
                    if name.trim_end_matches('\0') != device {
                        continue;
                    }
                    let (mut d3d, mut context) = (None, None);
                    D3D11CreateDevice(&adapter, D3D_DRIVER_TYPE_UNKNOWN, HMODULE::default(), D3D11_CREATE_DEVICE_BGRA_SUPPORT, None, D3D11_SDK_VERSION, Some(&mut d3d), None, Some(&mut context))?;
                    let (device, context) = (d3d.ok_or_else(|| anyhow::anyhow!("No Direct3D device"))?, context.ok_or_else(|| anyhow::anyhow!("No Direct3D context"))?);
                    let output: IDXGIOutput1 = output.cast()?;
                    let duplication = output.DuplicateOutput(&device).map_err(|e| anyhow::anyhow!("Desktop Duplication is not available for {name}: {e}"))?;
                    return Ok(Self { context, device, output: duplication, staging: None });
                }
            }
            anyhow::bail!("The display {device} is not connected")
        }
    }

    pub fn next_frame(&mut self, slot: &FrameSlot) -> Result<(), Problem> {
        unsafe {
            let mut info = DXGI_OUTDUPL_FRAME_INFO::default();
            let mut resource: Option<IDXGIResource> = None;
            match self.output.AcquireNextFrame(100, &mut info, &mut resource) {
                Ok(()) => {}
                Err(e) if e.code() == DXGI_ERROR_WAIT_TIMEOUT => return Ok(()),
                Err(e) if e.code() == DXGI_ERROR_ACCESS_LOST => return Err(Problem::AccessLost),
                Err(e) => return Err(Problem::Failed(format!("Desktop Duplication failed: {e}"))),
            }
            let copied = self.copy(resource, info.LastPresentTime != 0, slot);
            let _ = self.output.ReleaseFrame();
            copied.map_err(|e| Problem::Failed(format!("Desktop Duplication failed: {e}")))
        }
    }

    unsafe fn copy(&mut self, resource: Option<IDXGIResource>, changed: bool, slot: &FrameSlot) -> windows::core::Result<()> {
        let Some(resource) = resource.filter(|_| changed) else { return Ok(()) };
        let texture: ID3D11Texture2D = resource.cast()?;
        let mut desc = D3D11_TEXTURE2D_DESC::default();
        texture.GetDesc(&mut desc);
        let size = (desc.Width, desc.Height);
        if self.staging.as_ref().is_none_or(|(_, s)| *s != size) {
            let staging_desc = D3D11_TEXTURE2D_DESC {
                Usage: D3D11_USAGE_STAGING,
                BindFlags: 0,
                CPUAccessFlags: D3D11_CPU_ACCESS_READ.0 as u32,
                MiscFlags: 0,
                ..desc
            };
            let mut staging = None;
            self.device.CreateTexture2D(&staging_desc, None, Some(&mut staging))?;
            self.staging = staging.map(|t| (t, size));
        }
        let Some((staging, _)) = &self.staging else { return Ok(()) };
        self.context.CopyResource(staging, &texture);
        let mut mapped = D3D11_MAPPED_SUBRESOURCE::default();
        self.context.Map(staging, 0, D3D11_MAP_READ, 0, Some(&mut mapped))?;
        let pitch = mapped.RowPitch as usize;
        let bytes = std::slice::from_raw_parts(mapped.pData as *const u8, pitch * size.1 as usize).to_vec();
        self.context.Unmap(staging, 0);
        slot.publish(size.0, size.1, pitch, bytes);
        Ok(())
    }
}
