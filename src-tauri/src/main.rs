// Sem janela de terminal no Windows
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() {
    atrito_boards_lib::run()
}
