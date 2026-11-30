intrinsics! {
    pub unsafe extern "C" fn abort() -> ! {
        // In SBF, an architecture that doesn't support traps, unreachable code
        // paths get lowered into calls to `abort`
        unsafe {
            let syscall: extern "C" fn() -> ! = core::mem::transmute(3069975057u64); // murmur32 hash of "abort"
            syscall()
        }
    }
}
