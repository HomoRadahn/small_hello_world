#![no_std]
#![no_main]

use core::panic::PanicInfo;

use windows_sys::Win32::System::{
    Console::{GetStdHandle, STD_OUTPUT_HANDLE, WriteConsoleA},
    Threading::ExitProcess,
};

#[panic_handler]
fn panic(_: &PanicInfo) -> ! {
    unsafe { ExitProcess(1) }
}

#[unsafe(no_mangle)]
pub extern "system" fn mainCRTStartup() -> ! {
    let msg = b"Hello World";

    unsafe {
        let handle = GetStdHandle(STD_OUTPUT_HANDLE);

        WriteConsoleA(
            handle,
            msg.as_ptr(),
            11,
            core::ptr::null_mut(),
            core::ptr::null_mut(),
        );

        ExitProcess(0)
    }
}
