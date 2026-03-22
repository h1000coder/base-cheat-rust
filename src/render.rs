use imgui::Condition;

use crate::Config;

pub fn render_menu(ui: &imgui::Ui, is_open: &mut bool, config: &mut Config) {
    if !*is_open {
        return;
    }
    ui.window("Teste - Menu")
        .size([350.0, 450.0], Condition::FirstUseEver)
        .position([50.0, 50.0], Condition::FirstUseEver)
        .collapsible(true)
        .resizable(false)
        .build(|| {
            
            ui.text("Configurações do ESP");
            ui.separator();

            if ui.collapsing_header("ESP", imgui::TreeNodeFlags::DEFAULT_OPEN) {
                ui.indent_by(10.0);
                
                ui.checkbox("Ativar Box ESP", &mut config.esp_box);
                ui.checkbox("Skeleton ESP", &mut config.esp_skeleton);
                ui.slider("Distância Máxima", 50.0, 2000.0, &mut config.esp_distance);
                
                ui.unindent_by(10.0);
            }

            ui.separator();

            if ui.collapsing_header("Aimbot", imgui::TreeNodeFlags::empty()) {
                ui.indent_by(10.0);
                ui.slider("FOV", 10.0, 360.0, &mut config.aim_fov);
                ui.unindent_by(10.0);
            }

            ui.separator();

            if ui.button_with_size("Restaurar Padrões", [150.0, 30.0]) {
                *config = Config::default();
            }
            
            ui.same_line();
            

            if ui.button_with_size("Fechar", [100.0, 30.0]) {
                *is_open = false;
            }

            ui.separator();
            ui.text_disabled("Pressione INSERT para toggle");
        });
}

pub fn render_esp(ui: &imgui::Ui, config: &mut Config) {
    let time = ui.time() as f32;
    let draw_list = ui.get_background_draw_list();
    
    let io = ui.io();
    let screen_w = io.display_size[0];
    let screen_h = io.display_size[1];

    let center = [screen_w / 2.0, screen_h / 2.0];
    
    draw_list.add_circle(center, config.aim_fov, [1.0, 1.0, 0.0, 0.5])
        .thickness(2.0)
        .build();

    let crosshair_size = 10.0;
    draw_list.add_line(
        [center[0] - crosshair_size, center[1]],
        [center[0] + crosshair_size, center[1]],
        [0.0, 1.0, 0.0, 1.0],
    ).thickness(1.0).build();
    
    draw_list.add_line(
        [center[0], center[1] - crosshair_size],
        [center[0], center[1] + crosshair_size],
        [0.0, 1.0, 0.0, 1.0],
    ).thickness(1.0).build();

    let test_positions = [
    (
        center[0] + (time * 1.2).sin() * 300.0,
        center[1] + (time * 0.8).cos() * 150.0,
    ),
    (
        center[0] + (time * 0.6).cos() * 400.0,
        center[1] + (time * 1.4).sin() * 200.0,
    ),
    (
        center[0] + (time * 1.8).sin() * 200.0,
        center[1] + (time * 1.1).cos() * 300.0,
    ),
];
    for (x, y) in test_positions {
        let box_w = 60.0;
        let box_h = 120.0;
        
        draw_list.add_rect(
            [x - box_w/2.0, y - box_h/2.0],
            [x + box_w/2.0, y + box_h/2.0],
            [1.0, 0.0, 0.0, 1.0],
        ).thickness(2.0).build();

        draw_list.add_line(
            center,
            [x, y + box_h/2.0],
            [1.0, 1.0, 0.0, 0.7],
        ).thickness(1.0).build();

        draw_list.add_text([x - 20.0, y - box_h/2.0 - 20.0], [1.0, 1.0, 1.0, 1.0], "Player");
        
        let health = 0.75;
        let bar_w = box_w;
        let bar_h = 6.0;
        let bar_y = y + box_h/2.0 + 5.0;
        
        draw_list.add_rect(
            [x - bar_w/2.0, bar_y],
            [x + bar_w/2.0, bar_y + bar_h],
            [0.2, 0.2, 0.2, 0.8],
        ).filled(true)
        .build();
        
        let health_color = if health > 0.6 {
            [0.2, 1.0, 0.2, 1.0]
        } else if health > 0.3 {
            [1.0, 1.0, 0.2, 1.0]
        } else {
            [1.0, 0.2, 0.2, 1.0]
        };
        
        draw_list.add_rect(
            [x - bar_w/2.0, bar_y],
            [x - bar_w/2.0 + bar_w * health, bar_y + bar_h],
            health_color,
        ).filled(true)
        .build();
    }
}
