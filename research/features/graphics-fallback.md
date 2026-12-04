# GPU and graphics settings

Hardware acceleration toggles, renderer fallbacks, GPU choice.

## Products
- **G-Presenter** ([gpresenter.md](../gpresenter.md)): Video decoding on CPU or GPU; GPU choice on dual-graphics laptops.
- **FreeShow** ([freeshow.md](../freeshow.md)): GPU device selection and hardware-acceleration toggle; FAQ advises disabling NDI/stage mirror on weak hardware.
- **EasyWorship** ([easyworship.md](../easyworship.md)): Hardware list excludes Intel UHD, Quadro, Matrox, USB/wireless displays. Unsupported: VMs, USB video adapters, wireless displays, Quadro/FirePro.
- **Church Presenter** ([church-presenter.md](../church-presenter.md)): Render API chosen at runtime (Metal/OpenGL/Direct3D/software) with environment override and software fallback. Render API selectable (Direct3D, OpenGL, Metal, Software) with software fallback.
- **ProjectOn** ([projecton.md](../projecton.md)): "Force Software Rendering" for AMD Radeon crashes; preview FPS setting. AMD Radeon rendering fix; text-only stage mode for slow Wi-Fi or old computers.
- **Crater** ([crater.md](../indie/crater.md)): Graphics ladder D3D11 → OpenGL/WARP → software after failed launches or GPU-driver crashes. Failed launches step down D3D11 → OpenGL/WARP → software; after GPU crash next launch uses OpenGL.
- **SoftPresenter** ([softpresenter.md](../indie/softpresenter.md)): Draws on CPU when no graphics driver; may refuse 4K small text. Patched wgpu so Intel Mac graphics accept compute shaders; Metal, DX12, Vulkan, GL backends.
- **U-Control** ([u-control.md](../indie/u-control.md)): /lite/ ES5 pages polling every 1.5 s for 2011-era tablets. Lite controller with plain form posts relaying next to open Control page.
- **BaryMusic** ([barymusic.md](../indie/barymusic.md)): Settings for old laptops and cheap tablets with explanations.
- **SoftProjector** ([softprojector.md](../indie/softprojector.md)): Windows build ships ANGLE and software OpenGL.
- **SongShow Plus** ([songshow-plus.md](../songshow-plus.md)): DirectX 9 required; Intel 12th-gen+ and Ryzen iGPUs via D3D9On12 freeze; "Use GPU" setting disables full graphics mode.
- **Proclaim** ([proclaim.md](../proclaim.md)): Disable hardware acceleration setting.
