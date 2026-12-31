pub mod ajuda;
pub mod banner;
pub mod diario;
pub mod itens;
pub mod limpeza;
pub mod navegador;
pub mod pares;
pub mod processos;
pub mod programas;
pub mod rastro;
pub mod registro;
pub mod rscode;
pub mod sistema;
pub mod teclas;
pub mod ui;
pub mod winget;

/// Texto em UTF-16 terminado em zero, como a API do Windows espera.
pub fn utf16(texto: &str) -> Vec<u16> {
    texto.encode_utf16().chain([0]).collect()
}
