// Copyright 2020 The Chromium OS Authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.

use std::io::Error;
use std::os::unix::io::RawFd;
use std::ptr::null_mut;

use libc::{c_int, c_long, c_void, syscall, SYS_io_uring_enter, SYS_io_uring_setup};

use crate::bindings::*;

/// Returns the system error as the result;
pub type Result<T> = std::result::Result<T, c_int>;

pub unsafe fn io_uring_setup(num_entries: usize, params: &io_uring_params) -> Result<RawFd> {
    let ret = syscall(
        SYS_io_uring_setup as c_long,
        num_entries as c_int,
        params as *const _,
    );
    if ret < 0 {
        return Err(Error::last_os_error().raw_os_error().unwrap());
    }
    Ok(ret as RawFd)
}

// Returns the number of SQEs the kernel actually consumed/submitted this call
// (per io_uring_enter(2): "the number of I/Os successfully consumed"). This can
// be LESS than `to_submit` on a normal (non-error, non-EINTR) partial
// submission -- e.g. the kernel's io_submit_sqes() stops early if it hits a
// malformed SQE partway through a batch and IORING_SETUP_SUBMIT_ALL was not
// set. Callers MUST use the returned count (not just treat `Ok` as "all of
// to_submit went in"), or they risk silently orphaning the unsubmitted tail of
// the batch -- see URingContext::enter() in uring.rs.
pub unsafe fn io_uring_enter(fd: RawFd, to_submit: u64, to_wait: u64, flags: u32) -> Result<u32> {
    let ret = syscall(
        SYS_io_uring_enter as c_long,
        fd,
        to_submit as c_int,
        to_wait as c_int,
        flags as c_int,
        null_mut::<*mut c_void>(),
    );
    if ret < 0 {
        return Err(Error::last_os_error().raw_os_error().unwrap());
    }
    Ok(ret as u32)
}
