use std::mem::MaybeUninit;

pub(crate) fn alloc_uninit_slice<T>(len: usize) -> Result<Box<[MaybeUninit<T>]>, ()> {
    let mut v = Vec::new();
    v.try_reserve_exact(len).or(Err(()))?;
    unsafe { v.set_len(len) };
    Ok(v.into_boxed_slice())
}

pub(crate) fn alloc_default_slice<T: Default + Copy>(len: usize) -> Result<Box<[T]>, ()> {
    let mut slice = alloc_uninit_slice::<T>(len)?;
    slice.fill(MaybeUninit::new(T::default()));
    Ok(unsafe { slice.assume_init() })
}

/// Note: [`f64::signum`] never outputs 0, only +1 and -1, because [`f64`] zeroes are always signed
/// (-1.0, +1.0), so we use this helper function to make the behaviour consistent with Potrace.
pub(crate) fn sign0(val: f64) -> f64 {
    if val > 0.0 {
        1.0
    } else if val < 0.0 {
        -1.0
    } else {
        0.0
    }
}
