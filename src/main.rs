use std::{env, fs};
use imgui::{Condition, Context, FontConfig, FontSource};
use imgui_glium_renderer::Renderer;
use imgui_winit_support::{HiDpiMode, WinitPlatform};
use glium::{glutin, Surface};
use glutin::event::Event;
use glutin::event_loop::ControlFlow;
use windows::Win32::UI::Input::KeyboardAndMouse::{GetAsyncKeyState, VK_INSERT};
use std::time::Instant;
use windows::Win32::UI::WindowsAndMessaging::{HWND_TOPMOST, SWP_FRAMECHANGED, SWP_NOACTIVATE, SetWindowPos};


use crate::{adb::Adb, config::*, memory::InternalMemory };


mod dll;
mod render;
mod config;
mod window;
mod offsets;
mod memory;
mod adb;


const AOTBST_DLL: &[u8] = include_bytes!("../AotBst.dll");
const PVM_DLL: &[u8] = include_bytes!("../Client.dll");


fn main() {    
    // 1. Setup da janela
    let mut insert_pressed = false;
    let event_loop = glutin::event_loop::EventLoop::new();
    let window_builder = glutin::window::WindowBuilder::new()
        .with_title("Overlay ESP")
        .with_decorations(false)
        .with_transparent(true)
        .with_always_on_top(true);
        
    /*dll::extract_dll("AotBst.dll", AOTBST_DLL);
    dll::extract_dll("Client.dll", PVM_DLL);

    dll::inject_dll(env::temp_dir().join("AotBst.dll").to_str().unwrap());
    dll::inject_dll(env::temp_dir().join("Client.dll").to_str().unwrap());

    let pvm_path = env::temp_dir().join("pvm.txt");

    match fs::read_to_string(&pvm_path) {
        Ok(content) => {
            
            let adb_path = adb::get_hd_adb_path().expect("Erro ao pegar path");
            

            let mut adb = Adb::new(&adb_path);

            adb.kill();

            adb.start();

            let mut il2cpp = 0;

            if let Some(base) = adb.find_module("com.dts.freefireth", "libil2cpp.so")
            {
                println!("Base {:#x}", base);
                il2cpp = base;
            } else {
                println!("Erro ao pegar il2cpp");
            }

            let pvm_value = usize::from_str_radix(&content.trim().strip_prefix("0x").unwrap(), 16).unwrap();
            let init_base = 0x9a5377b4;
            let _  = offsets::BASE_OFFSETS.set(offsets::BaseOffsets { p_vm: pvm_value, il2cpp: il2cpp as usize, init_base: init_base});
            let base = offsets::BASE_OFFSETS.get().unwrap();

            //Inicializar memoria

            let mut mem = memory::InternalMemory::new(base.p_vm as isize, env::temp_dir().join("AotBst.dll")).unwrap();

            let player_name_len = mem.read::<i32>((base.p_vm as isize + base.il2cpp as isize + base.il2cpp as isize + 0x294 as isize + 0x8 as isize).try_into().unwrap());

            println!("{}", player_name_len.unwrap())

        }
        Err(_) => {
            println!("Erro no pvm")
        }
    }  */

    let context_builder = glutin::ContextBuilder::new()
        .with_vsync(true);

    let display = glium::Display::new(window_builder, context_builder, &event_loop)
        .expect("Failed to create display");

    let target_window = window::find_window("Counter-Strike 2");
    if target_window.0 == 0 {
    std::fs::write("error.txt", "Janela do MSI não encontrada").ok();
    return;
}
    
    let hwnd = window::get_hwnd(display.gl_window().window());
    window::make_overlay(hwnd);
    unsafe {
    let _ = SetWindowPos(
        hwnd,
        HWND_TOPMOST,
        0, 0, 0, 0,
        SWP_NOACTIVATE | SWP_FRAMECHANGED,
    );
}

    window::set_click_through(hwnd, false);
    // 2. Configura ImGui
    let mut imgui = Context::create();
    imgui.set_ini_filename(None);
    
    let font_size = 16.0;
    imgui.fonts().add_font(&[FontSource::DefaultFontData {
        config: Some(FontConfig {
            size_pixels: font_size,
            ..FontConfig::default()
        }),
    }]); 

    // 3. Platform
    let mut platform = WinitPlatform::init(&mut imgui);
    
    platform.attach_window(imgui.io_mut(), display.gl_window().window(), HiDpiMode::Rounded);
    // 4. Renderer
    let mut renderer = Renderer::init(&mut imgui, &display)
        .expect("Failed to initialize renderer");
    // 5. Estado
    let mut config = Config::default();
    let mut show_menu = true;
    let mut last_frame = Instant::now();

    // 6. Loop principal
    event_loop.run(move |event, _, control_flow| {
    *control_flow = ControlFlow::Poll;
    
    let gl_window = display.gl_window();
    // 🔥 Passe o evento completo aqui
    platform.handle_event(imgui.io_mut(), gl_window.window(), &event);
    

    match event {
        Event::NewEvents(_) => {
            let now = Instant::now();
            imgui.io_mut().update_delta_time(now - last_frame);
            last_frame = now;
        }

        Event::MainEventsCleared => {
            unsafe {
                let key_state = GetAsyncKeyState(VK_INSERT.0 as i32);

        if key_state & 0x8000u16 as i16 != 0 {
            if !insert_pressed {
                show_menu = !show_menu;
                window::set_click_through(hwnd, !show_menu);
                insert_pressed = true;
            }
        } else {
            insert_pressed = false;
        }
            }
            platform.prepare_frame(imgui.io_mut(), gl_window.window())
                .expect("Failed to prepare frame");
            gl_window.window().request_redraw();
        }

        Event::RedrawRequested(_) => {

            let ui = imgui.frame();

            render::render_menu(&ui, &mut show_menu, &mut config);

            if config.esp_box {
                render::render_esp(&ui, &mut config);
            }

            if !ui.is_any_item_active() && !show_menu && !config.esp_box {
                ui.window("Dummy").size([1.0, 1.0], Condition::Always)
                        .position([-100.0, -100.0], Condition::Always)
                        .no_decoration()
                        .build(|| {});
            }

            platform.prepare_render(&ui, gl_window.window());

            let draw_data = imgui.render();
            
            

            let mut target = display.draw();
            target.clear_color_srgb(0.0, 0.0, 0.0, 0.0);

            renderer.render(&mut target, &draw_data).unwrap();
            target.finish().unwrap();
            let rect = window::get_rect(target_window);
            window::move_overlay(hwnd, rect);
                
        },
        _ => {}
    }
});
}