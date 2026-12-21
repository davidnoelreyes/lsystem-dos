//! Escritorio: iconos, menú inicio, barra de tareas, menú contextual.
use alloc::string::String;
use alloc::vec::Vec;
use super::gfx::Rect;
use super::widgets::menu::MenuItem;

#[derive(Clone, Debug)]
pub struct DesktopIcon { pub name:String, pub rect:Rect, pub app_id:u16 }

pub fn default_icons(w:i32)->Vec<DesktopIcon> {
    let mut v=Vec::new();
    let x = w-110;
    let names = [("Mi Equipo",1u16),("Explorador",2u16),("Terminal",3u16),("App Store",4u16),("Links2",5u16),("Monitor",6u16),("Config",7u16)];
    for (i,(n,id)) in names.iter().enumerate() {
        v.push(DesktopIcon{ name:String::from(*n), rect:Rect::new(x, 20 + (i as i32)*90, 84, 74), app_id:*id });
    }
    v
}

pub fn desktop_context_menu(x:i32,y:i32)->(i32,i32,Vec<MenuItem>) {
    (x,y,alloc::vec![
        MenuItem{label:String::from("Actualizar"), id:1, enabled:true},
        MenuItem{label:String::from("Nueva Carpeta"), id:2, enabled:true},
        MenuItem{label:String::from("Tema Claro/Oscuro"), id:3, enabled:true},
        MenuItem{label:String::from("Propiedades"), id:4, enabled:true},
    ])
}

pub fn start_menu_items() -> Vec<MenuItem> {
    alloc::vec![
        MenuItem{label:String::from("Explorador de Archivos"), id:2, enabled:true},
        MenuItem{label:String::from("Terminal DOS"), id:3, enabled:true},
        MenuItem{label:String::from("App Store DOS"), id:4, enabled:true},
        MenuItem{label:String::from("Navegador Links2"), id:5, enabled:true},
        MenuItem{label:String::from("Monitor del Sistema"), id:6, enabled:true},
        MenuItem{label:String::from("Configuracion"), id:7, enabled:true},
        MenuItem{label:String::from("Apagar"), id:99, enabled:true},
    ]
}
