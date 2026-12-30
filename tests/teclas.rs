//! Digita de verdade numa janela de verdade, com o processo das teclas rodando.
//! Mexe no teclado e no foco: não use o computador enquanto este teste roda.

#![cfg(windows)]

use std::{
    process::{Child, Command},
    ptr::null_mut,
    thread::sleep,
    time::{Duration, Instant},
};

use ikersetup::{pares, teclas, utf16};
use windows_sys::Win32::{
    Foundation::HWND,
    System::Threading::{EVENT_MODIFY_STATE, OpenEventW, SetEvent},
    UI::{
        Input::KeyboardAndMouse::{
            GetAsyncKeyState, GetKeyboardLayout, HKL, INPUT, INPUT_0, INPUT_KEYBOARD, KEYBDINPUT,
            KEYEVENTF_KEYUP, KLF_ACTIVATE, LoadKeyboardLayoutW, MAPVK_VK_TO_VSC, MapVirtualKeyExW,
            SendInput, SetFocus, VK_ESCAPE, VK_LSHIFT, VK_MENU, VK_OEM_7, VkKeyScanExW,
        },
        WindowsAndMessaging::{
            CreateWindowExW, DispatchMessageW, ES_MULTILINE, GetForegroundWindow, GetWindowTextW,
            MSG, PM_REMOVE, PeekMessageW, SendMessageW, SetForegroundWindow, SetWindowTextW,
            TranslateMessage, WS_OVERLAPPEDWINDOW, WS_VISIBLE,
        },
    },
};

const EM_GETSEL: u32 = 0x00B0;
const SHIFT: u8 = 1;

const EUA: &str = "00000409";
const ABNT2: &str = "00010416";
const EUA_INTERNACIONAL: &str = "00020409";

#[derive(PartialEq)]
enum Ritmo {
    /// Um evento por vez, dando tempo para a janela reagir.
    Normal,
    /// Tudo de uma vez, como quem digita muito rápido.
    Rajada,
}

struct Editor(HWND);

impl Editor {
    fn abrir() -> Self {
        let (classe, vazio) = (utf16("EDIT"), utf16(""));
        let estilo = WS_OVERLAPPEDWINDOW | WS_VISIBLE | ES_MULTILINE as u32;
        let janela = unsafe {
            CreateWindowExW(
                0,
                classe.as_ptr(),
                vazio.as_ptr(),
                estilo,
                50,
                50,
                400,
                200,
                null_mut(),
                null_mut(),
                null_mut(),
                std::ptr::null(),
            )
        };
        assert!(!janela.is_null());
        let editor = Self(janela);
        editor.focar();
        editor
    }

    fn focar(&self) {
        let janela = self.0;
        let inicio = Instant::now();
        while unsafe { GetForegroundWindow() } != janela {
            assert!(
                inicio.elapsed() < Duration::from_secs(5),
                "o foco está preso em \"{}\"",
                Self(unsafe { GetForegroundWindow() }).texto()
            );
            // Esc fecha o menu Iniciar, se for ele; e o Windows só cede o foco a
            // quem acabou de receber uma tecla.
            let teclas = [VK_ESCAPE, VK_MENU].map(|vk| apertar(vk, false, null_mut())).concat();
            unsafe {
                SendInput(teclas.len() as u32, teclas.as_ptr(), size_of::<INPUT>() as i32);
                SetForegroundWindow(janela);
            }
            self.processar(50);
        }
        unsafe { SetFocus(janela) };
    }

    /// Digita num texto em branco e devolve como ficaram o texto e a seleção.
    fn digitar(&self, eventos: &[INPUT], ritmo: Ritmo) -> (String, (isize, isize)) {
        for _ in 0..5 {
            self.focar();
            unsafe { SetWindowTextW(self.0, utf16("").as_ptr()) };
            let por_vez = if ritmo == Ritmo::Rajada { eventos.len() } else { 1 };
            for parte in eventos.chunks(por_vez) {
                unsafe {
                    SendInput(parte.len() as u32, parte.as_ptr(), size_of::<INPUT>() as i32);
                }
                self.processar(10);
            }
            self.processar(60);
            // Se outra janela roubou o foco, a digitação foi parar nela: não vale.
            if unsafe { GetForegroundWindow() } == self.0 {
                return (self.texto(), self.selecao());
            }
        }
        panic!("outra janela não para de roubar o foco");
    }

    /// Entrega as mensagens da janela por alguns milissegundos.
    fn processar(&self, ms: u64) {
        let inicio = Instant::now();
        while inicio.elapsed() < Duration::from_millis(ms) {
            unsafe {
                let mut mensagem: MSG = std::mem::zeroed();
                while PeekMessageW(&mut mensagem, null_mut(), 0, 0, PM_REMOVE) != 0 {
                    TranslateMessage(&mensagem);
                    DispatchMessageW(&mensagem);
                }
            }
            sleep(Duration::from_millis(2));
        }
    }

    fn texto(&self) -> String {
        let mut texto = [0u16; 256];
        let tamanho = unsafe { GetWindowTextW(self.0, texto.as_mut_ptr(), texto.len() as i32) };
        String::from_utf16_lossy(&texto[..tamanho as usize])
    }

    /// Início e fim da seleção; iguais quando há só o cursor.
    fn selecao(&self) -> (isize, isize) {
        let selecao = unsafe { SendMessageW(self.0, EM_GETSEL, 0, 0) };
        (selecao & 0xFFFF, selecao >> 16 & 0xFFFF)
    }
}

fn evento(vk: u16, opcoes: u32, layout: HKL) -> INPUT {
    let codigo = unsafe { MapVirtualKeyExW(vk.into(), MAPVK_VK_TO_VSC, layout) } as u16;
    let ki = KEYBDINPUT { wVk: vk, wScan: codigo, dwFlags: opcoes, time: 0, dwExtraInfo: 0 };
    INPUT { r#type: INPUT_KEYBOARD, Anonymous: INPUT_0 { ki } }
}

/// Aperta e solta a tecla, com o Shift se preciso, como uma pessoa faria.
fn apertar(vk: u16, shift: bool, layout: HKL) -> Vec<INPUT> {
    let mut eventos = vec![evento(vk, 0, layout), evento(vk, KEYEVENTF_KEYUP, layout)];
    if shift {
        eventos.insert(0, evento(VK_LSHIFT, 0, layout));
        eventos.push(evento(VK_LSHIFT, KEYEVENTF_KEYUP, layout));
    }
    eventos
}

fn eventos_de(texto: &str, layout: HKL) -> Vec<INPUT> {
    texto
        .chars()
        .flat_map(|caractere| {
            let tecla = unsafe { VkKeyScanExW(caractere as u16, layout) };
            assert_ne!(tecla, -1, "o layout não tem {caractere}");
            apertar((tecla & 0xFF) as u16, (tecla >> 8) as u8 & SHIFT != 0, layout)
        })
        .collect()
}

fn usar_layout(editor: &Editor, id: &str) -> HKL {
    unsafe { LoadKeyboardLayoutW(utf16(id).as_ptr(), KLF_ACTIVATE) };
    editor.processar(50);
    unsafe { GetKeyboardLayout(0) }
}

struct Residente(Child);

impl Residente {
    fn iniciar() -> Self {
        let processo = Command::new(env!("CARGO_BIN_EXE_ikersetup-keys")).spawn().unwrap();
        let residente = Self(processo);
        let inicio = Instant::now();
        while !teclas::ligadas() {
            assert!(inicio.elapsed() < Duration::from_secs(5), "o processo não iniciou");
            sleep(Duration::from_millis(10));
        }
        sleep(Duration::from_millis(200));
        residente
    }

    fn parar(mut self) {
        let evento =
            unsafe { OpenEventW(EVENT_MODIFY_STATE, 0, utf16(teclas::EVENTO_PARAR).as_ptr()) };
        assert!(!evento.is_null());
        unsafe { SetEvent(evento) };
        assert!(self.0.wait().unwrap().success());
        assert!(!teclas::ligadas());
    }
}

impl Drop for Residente {
    fn drop(&mut self) {
        let _ = self.0.kill();
    }
}

#[test]
fn fecha_os_pares_em_qualquer_layout() {
    assert!(!teclas::ligadas(), "desligue as teclas antes: ikersetup teclas desligar");
    let originais = pares::ligados();
    pares::salvar(&[true; 5]).unwrap();
    let editor = Editor::abrir();

    let residente = Residente::iniciar();
    for (id, digitados) in [
        (EUA, &["(", "[", "{", "\"", "'"][..]),
        (ABNT2, &["(", "[", "{", "\"", "'"][..]),
        (EUA_INTERNACIONAL, &["(", "[", "{"][..]),
    ] {
        let layout = usar_layout(&editor, id);
        for abre in digitados {
            let par = pares::PARES.iter().find(|par| abre.starts_with(par.abre)).unwrap();
            let (abre, fecha) = (par.abre, par.fecha);
            assert_eq!(
                editor.digitar(&eventos_de(&abre.to_string(), layout), Ritmo::Normal),
                (format!("{abre}{fecha}"), (1, 1)),
                "layout {id}"
            );
            for ritmo in [Ritmo::Normal, Ritmo::Rajada] {
                assert_eq!(
                    editor.digitar(&eventos_de(&format!("a{abre}xY"), layout), ritmo),
                    (format!("a{abre}xY{fecha}"), (4, 4)),
                    "layout {id}"
                );
            }
        }
        assert!(unsafe { GetAsyncKeyState(VK_LSHIFT.into()) } >= 0, "o Shift ficou preso");
    }

    // As aspas continuam servindo de acento onde são teclas mortas.
    let layout = usar_layout(&editor, EUA_INTERNACIONAL);
    let acento = [apertar(VK_OEM_7, false, layout), eventos_de("a", layout)].concat();
    assert_eq!(editor.digitar(&acento, Ritmo::Normal).0, "á");
    residente.parar();

    // Um par desligado volta a ser uma tecla comum.
    pares::salvar(&[false, true, true, true, true]).unwrap();
    let residente = Residente::iniciar();
    let layout = usar_layout(&editor, EUA);
    assert_eq!(editor.digitar(&eventos_de("([", layout), Ritmo::Normal).0, "([]");
    residente.parar();

    pares::salvar(&originais).unwrap();
}
