use core::ffi::c_void;
use uefi::guid;
use uefi::table::boot::BootServices;
use uefi::Guid;

// GUID EFI_SIMPLE_AUDIO_PROTOCOL
const SIMPLE_AUDIO_GUID: Guid = guid!("a4527a7f-de83-42b6-b544-1e4e2b4e0e5a");

#[repr(C)]
struct SimpleAudioProtocol {
    get_capabilities: unsafe extern "efiapi" fn(*mut SimpleAudioProtocol, *mut c_void) -> uefi::Status,
    set_mode: unsafe extern "efiapi" fn(*mut SimpleAudioProtocol, *mut c_void) -> uefi::Status,
    play: unsafe extern "efiapi" fn(*mut SimpleAudioProtocol, *const c_void, usize) -> uefi::Status,
    stop: unsafe extern "efiapi" fn(*mut SimpleAudioProtocol) -> uefi::Status,
    set_volume: unsafe extern "efiapi" fn(*mut SimpleAudioProtocol, u8) -> uefi::Status,
    get_volume: unsafe extern "efiapi" fn(*mut SimpleAudioProtocol, *mut u8) -> uefi::Status,
    get_status: unsafe extern "efiapi" fn(*mut SimpleAudioProtocol, *mut u8) -> uefi::Status,
}

/// Проигрывает WAV (PCM 16-bit). Если SimpleAudio недоступен — молчит.
pub fn play_wav(bs: &BootServices, wav: &[u8]) {
    if wav.len() < 44 || &wav[0..4] != b"RIFF" || &wav[8..12] != b"WAVE" {
        return;
    }

    // парсим data chunk
    let mut off = 12usize;
    let mut data: &[u8] = &[];
    while off + 8 <= wav.len() {
        let id = &wav[off..off + 4];
        let size = u32::from_le_bytes([
            wav[off + 4],
            wav[off + 5],
            wav[off + 6],
            wav[off + 7],
        ]) as usize;
        if id == b"data" {
            let end = core::cmp::min(off + 8 + size, wav.len());
            data = &wav[off + 8..end];
            break;
        }
        off += 8 + size;
    }
    if data.is_empty() {
        return;
    }

    // locate_protocol по GUID — через BootServices::handle_protocol? В 0.28 есть
    // locate_protocol::<T>() только для типов, реализующих Protocol.
    // Используем handle_protocol с сырым указателем через open_protocol.
    // Простейший путь: locate_handle_buffer(ByProtocol, &GUID) + handle_protocol.
    let handles = unsafe {
        bs.locate_handle_buffer(uefi::table::boot::SearchType::ByProtocol(
            &SIMPLE_AUDIO_GUID,
        ))
    };
    let Ok(handles) = handles else { return };
    let Some(&handle) = handles.first() else { return };

    let mut proto_ptr: *mut SimpleAudioProtocol = core::ptr::null_mut();
    let status = unsafe {
        bs.handle_protocol(
            handle,
            &SIMPLE_AUDIO_GUID,
            &mut proto_ptr as *mut _ as *mut *mut c_void,
        )
    };
    if status.is_err() || proto_ptr.is_null() {
        return;
    }

    let audio = proto_ptr;
    unsafe {
        let _ = ((*audio).stop)(audio);
    }

    // играем блоками по 4 КБ
    let mut pos = 0usize;
    while pos < data.len() {
        let chunk_end = core::cmp::min(pos + 4096, data.len());
        let chunk = &data[pos..chunk_end];
        unsafe {
            let _ = ((*audio).play)(
                audio,
                chunk.as_ptr() as *const c_void,
                chunk.len(),
            );
        }
        pos = chunk_end;
    }

    unsafe {
        let _ = ((*audio).stop)(audio);
    }
}
