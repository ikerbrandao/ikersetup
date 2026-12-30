//! Processo residente das teclas inteligentes.
//!
//! Fica parado esperando o teclado. Quando você digita, por exemplo, `(`, ele
//! engole a tecla e digita `()` seguido de seta para a esquerda, deixando o
//! cursor no meio. Quem liga, desliga e configura é o `ikersetup`.

#![windows_subsystem = "windows"]

use std::{
    cell::Cell,
    ptr::{null, null_mut},
};

use ikersetup::{
    pares::{self, PARES},
    teclas::{EVENTO_PARAR, MUTEX},
    utf16,
};
use windows_sys::Win32::{
    Foundation::{ERROR_ALREADY_EXISTS, GetLastError, LPARAM, LRESULT, WAIT_OBJECT_0, WPARAM},
    System::{
        LibraryLoader::GetModuleHandleW,
        Threading::{
            CreateEventW, CreateMutexW, GetCurrentThread, INFINITE, SetThreadPriority,
            THREAD_PRIORITY_TIME_CRITICAL,
        },
    },
    UI::{
        Input::KeyboardAndMouse::{
            GetAsyncKeyState, GetKeyboardLayout, HKL, INPUT, INPUT_0, INPUT_KEYBOARD, KEYBDINPUT,
            KEYEVENTF_EXTENDEDKEY, KEYEVENTF_KEYUP, KEYEVENTF_UNICODE, MAPVK_VK_TO_VSC,
            MapVirtualKeyW, SendInput, ToUnicodeEx, VK_CONTROL, VK_LCONTROL, VK_LEFT, VK_LMENU,
            VK_LSHIFT, VK_LWIN, VK_MENU, VK_RCONTROL, VK_RMENU, VK_RSHIFT, VK_RWIN, VK_SHIFT,
            VkKeyScanExW,
        },
        WindowsAndMessaging::{
            CallNextHookEx, GetForegroundWindow, GetWindowThreadProcessId, HC_ACTION,
            KBDLLHOOKSTRUCT, LLKHF_UP, MSG, MsgWaitForMultipleObjects, PM_REMOVE, PeekMessageW,
            QS_ALLINPUT, SetWindowsHookExW, UnhookWindowsHookEx, WH_KEYBOARD_LL,
        },
    },
};

/// Marca as teclas que nós mesmos enviamos, para não reagir a elas.
const ASSINATURA: usize = 0x494B_4552;

// Mesmos bits que o VkKeyScanExW usa.
const SHIFT: u8 = 1;
const CTRL: u8 = 2;
const ALT: u8 = 4;

/// Uma tecla física (com seus modificadores) que produz a abertura de um par.
#[derive(Clone, Copy)]
struct Atalho {
    vk: u16,
    modificadores: u8,
    par: usize,
}

type Tabela = [Option<Atalho>; PARES.len()];

thread_local! {
    static LIGADOS: Cell<[bool; PARES.len()]> = const { Cell::new([false; PARES.len()]) };
    static LAYOUT: Cell<HKL> = const { Cell::new(null_mut()) };
    static TABELA: Cell<Tabela> = const { Cell::new([None; PARES.len()]) };
    /// Tecla cujo "apertar" foi engolido: o "soltar" dela também precisa ser.
    static ENGOLIDA: Cell<u16> = const { Cell::new(0) };
}

fn main() {
    let (mutex, evento) = (utf16(MUTEX), utf16(EVENTO_PARAR));
    unsafe {
        // O Windows libera o mutex quando o processo termina.
        CreateMutexW(null(), 0, mutex.as_ptr());
        if GetLastError() == ERROR_ALREADY_EXISTS {
            return;
        }
        // Rearma sozinho: um pedido antigo não pode derrubar a próxima partida.
        let parar = CreateEventW(null(), 0, 0, evento.as_ptr());
        LIGADOS.set(pares::ligados());

        // Todo o teclado do sistema passa por aqui: com a CPU ocupada, esta
        // thread não pode ficar na fila. Ela dorme o resto do tempo.
        SetThreadPriority(GetCurrentThread(), THREAD_PRIORITY_TIME_CRITICAL);
        let gancho = SetWindowsHookExW(WH_KEYBOARD_LL, Some(gancho), GetModuleHandleW(null()), 0);
        if gancho.is_null() {
            return;
        }
        while MsgWaitForMultipleObjects(1, &parar, 0, INFINITE, QS_ALLINPUT) != WAIT_OBJECT_0 {
            let mut mensagem: MSG = std::mem::zeroed();
            while PeekMessageW(&mut mensagem, null_mut(), 0, 0, PM_REMOVE) != 0 {}
        }
        UnhookWindowsHookEx(gancho);
    }
}

unsafe extern "system" fn gancho(codigo: i32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    unsafe {
        if codigo == HC_ACTION as i32 {
            let tecla = &*(lparam as *const KBDLLHOOKSTRUCT);
            if tecla.dwExtraInfo != ASSINATURA && engolir(tecla) {
                return 1;
            }
        }
        CallNextHookEx(null_mut(), codigo, wparam, lparam)
    }
}

/// Trata uma tecla e diz se o resto do sistema deve deixar de vê-la.
fn engolir(tecla: &KBDLLHOOKSTRUCT) -> bool {
    let vk = tecla.vkCode as u16;
    if tecla.flags & LLKHF_UP != 0 {
        let engolida = ENGOLIDA.get() == vk;
        if engolida {
            ENGOLIDA.set(0);
        }
        return engolida;
    }

    atualizar_tabela();
    let tabela = TABELA.get();
    if !tabela.iter().flatten().any(|atalho| atalho.vk == vk)
        || apertada(VK_LWIN)
        || apertada(VK_RWIN)
    {
        return false;
    }
    let modificadores = [(VK_SHIFT, SHIFT), (VK_CONTROL, CTRL), (VK_MENU, ALT)]
        .into_iter()
        .filter(|(vk, _)| apertada(*vk))
        .fold(0, |soma, (_, bit)| soma | bit);
    let Some(atalho) =
        tabela.iter().flatten().find(|a| a.vk == vk && a.modificadores == modificadores)
    else {
        return false;
    };
    // Se o Windows recusar o envio, a tecla original segue seu caminho.
    let digitou = digitar(PARES[atalho.par].abre, PARES[atalho.par].fecha);
    if digitou {
        ENGOLIDA.set(vk);
    }
    digitou
}

fn apertada(vk: u16) -> bool {
    unsafe { GetAsyncKeyState(vk.into()) < 0 }
}

/// Refaz a tabela quando o layout de teclado da janela em foco muda.
fn atualizar_tabela() {
    let mut layout =
        unsafe { GetKeyboardLayout(GetWindowThreadProcessId(GetForegroundWindow(), null_mut())) };
    if layout.is_null() {
        // Janelas de console antigas não informam o layout: vale o último visto.
        if !LAYOUT.get().is_null() {
            return;
        }
        layout = unsafe { GetKeyboardLayout(0) };
    }
    if layout != LAYOUT.get() {
        LAYOUT.set(layout);
        TABELA.set(montar_tabela(layout));
    }
}

fn montar_tabela(layout: HKL) -> Tabela {
    let ligados = LIGADOS.get();
    std::array::from_fn(|par| {
        if !ligados[par] {
            return None;
        }
        let abre = PARES[par].abre as u16;
        let achado = unsafe { VkKeyScanExW(abre, layout) };
        let atalho = Atalho { vk: (achado & 0xFF) as u16, modificadores: (achado >> 8) as u8, par };
        // Em layouts como o "Estados Unidos (Internacional)" as aspas são teclas
        // mortas, usadas para acentuar. Interceptá-las impediria digitar "á".
        (achado != -1 && produz(&atalho, abre, layout)).then_some(atalho)
    })
}

/// Confere se a tecla digita mesmo o caractere, direto, sem ser tecla morta.
fn produz(atalho: &Atalho, caractere: u16, layout: HKL) -> bool {
    /// Não mexe no estado do teclado (acento pendente, por exemplo).
    const SEM_EFEITO_COLATERAL: u32 = 1 << 2;

    let mut estado = [0u8; 256];
    for (bit, vk) in [(SHIFT, VK_SHIFT), (CTRL, VK_CONTROL), (ALT, VK_MENU)] {
        if atalho.modificadores & bit != 0 {
            estado[vk as usize] = 0x80;
        }
    }
    let mut saida = [0u16; 8];
    let quantidade = unsafe {
        ToUnicodeEx(
            atalho.vk.into(),
            0,
            estado.as_ptr(),
            saida.as_mut_ptr(),
            saida.len() as i32,
            SEM_EFEITO_COLATERAL,
            layout,
        )
    };
    quantidade == 1 && saida[0] == caractere
}

fn digitar(abre: char, fecha: char) -> bool {
    // Para digitar "(" o Shift está apertado, e Shift+Esquerda selecionaria
    // texto em vez de mover o cursor. Soltamos e devolvemos no fim.
    let seguradas = [VK_RMENU, VK_LMENU, VK_RCONTROL, VK_LCONTROL, VK_RSHIFT, VK_LSHIFT]
        .into_iter()
        .filter(|vk| apertada(*vk));

    let mut entrada: Vec<INPUT> = Vec::with_capacity(18);
    entrada.extend(seguradas.clone().map(|vk| tecla(vk, KEYEVENTF_KEYUP)));
    for caractere in [abre, fecha] {
        entrada.push(evento(0, caractere as u16, KEYEVENTF_UNICODE));
        entrada.push(evento(0, caractere as u16, KEYEVENTF_UNICODE | KEYEVENTF_KEYUP));
    }
    entrada.push(tecla(VK_LEFT, 0));
    entrada.push(tecla(VK_LEFT, KEYEVENTF_KEYUP));
    entrada.extend(seguradas.rev().map(|vk| tecla(vk, 0)));
    unsafe { SendInput(entrada.len() as u32, entrada.as_ptr(), size_of::<INPUT>() as i32) != 0 }
}

fn tecla(vk: u16, opcoes: u32) -> INPUT {
    let estendida = matches!(vk, VK_LEFT | VK_RMENU | VK_RCONTROL);
    let codigo = unsafe { MapVirtualKeyW(vk.into(), MAPVK_VK_TO_VSC) } as u16;
    evento(vk, codigo, opcoes | if estendida { KEYEVENTF_EXTENDEDKEY } else { 0 })
}

fn evento(vk: u16, codigo: u16, opcoes: u32) -> INPUT {
    INPUT {
        r#type: INPUT_KEYBOARD,
        Anonymous: INPUT_0 {
            ki: KEYBDINPUT {
                wVk: vk,
                wScan: codigo,
                dwFlags: opcoes,
                time: 0,
                dwExtraInfo: ASSINATURA,
            },
        },
    }
}
