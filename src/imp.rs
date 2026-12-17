use core::ffi::{c_char, c_int, c_long, c_uchar, c_uint, c_void};

// Re-export libc types used in signatures.
pub use libc::{FILE, gid_t, mode_t, off_t, pid_t, size_t, ssize_t, uid_t};

// Why re-export the whole crate: libc is expected to move from 0.2 to
// 1.0 at some point.  Cargo treats 0.2 and 1.0 as unrelated crates and
// will build both into one dependency graph without complaint, and rustc
// treats their `FILE`s as unrelated types.  Nothing in today's toolchain
// reconciles the two; Cargo's public-dependency support (RFC 3516,
// nightly-only as of this writing) would at most warn about the mismatch.
// So once a dependent and this crate disagree on libc's major version,
// every call that passes a `FILE` between them stops compiling.  With
// this re-export, dependents can always reach the libc we were built
// against.
/// The [`libc`](https://docs.rs/libc) crate these bindings are declared
/// against.
///
/// [`FILE`] is libc's own type, so a `*mut FILE` from `libbsd_sys::libc`
/// (for example from [`libc::fopen`]) is guaranteed to fit [`fgetln`],
/// [`fpurge`], and the other `FILE`-taking functions here, even if the
/// rest of your dependency graph uses a different major version of
/// `libc`.  See [Types from `libc`](crate#types-from-libc).
pub use libc;

// ---------------------------------------------------------------------------
// <bsd/string.h>
// ---------------------------------------------------------------------------

unsafe extern "C" {
    pub fn strlcpy(dst: *mut c_char, src: *const c_char, siz: size_t) -> size_t;
    pub fn strlcat(dst: *mut c_char, src: *const c_char, siz: size_t) -> size_t;
    pub fn strmode(mode: mode_t, str_: *mut c_char);
    // OpenBSD has no strnstr (suggests strstr instead).
    #[cfg(not(target_os = "openbsd"))]
    pub fn strnstr(s: *const c_char, find: *const c_char, slen: size_t) -> *mut c_char;
    // explicit_bzero is absent on macOS and NetBSD.
    #[cfg(any(target_os = "linux", target_os = "freebsd", target_os = "openbsd"))]
    pub fn explicit_bzero(buf: *mut c_void, len: size_t);
}

// ---------------------------------------------------------------------------
// <bsd/stdlib.h>
// ---------------------------------------------------------------------------

unsafe extern "C" {
    pub fn arc4random() -> u32;
    pub fn arc4random_buf(buf: *mut c_void, n: size_t);
    pub fn arc4random_uniform(upper_bound: u32) -> u32;
    // arc4random_stir/arc4random_addrandom are no-ops kept for
    // compatibility in modern implementations.  FreeBSD and OpenBSD
    // removed them; NetBSD's libc and libbsd still export them.
    #[cfg(any(target_os = "linux", target_os = "netbsd"))]
    pub fn arc4random_stir();
    #[cfg(any(target_os = "linux", target_os = "netbsd"))]
    pub fn arc4random_addrandom(dat: *mut c_uchar, datlen: c_int);

    // dehumanize_number comes from NetBSD, whose libc still has it.
    #[cfg(any(target_os = "linux", target_os = "netbsd"))]
    pub fn dehumanize_number(str_: *const c_char, size: *mut i64) -> c_int;

    pub fn getprogname() -> *const c_char;
    pub fn setprogname(name: *const c_char);

    pub fn heapsort(
        base: *mut c_void,
        nmemb: size_t,
        size: size_t,
        cmp: Option<unsafe extern "C" fn(*const c_void, *const c_void) -> c_int>,
    ) -> c_int;
    pub fn mergesort(
        base: *mut c_void,
        nmemb: size_t,
        size: size_t,
        cmp: Option<unsafe extern "C" fn(*const c_void, *const c_void) -> c_int>,
    ) -> c_int;
    pub fn radixsort(
        base: *mut *const c_uchar,
        nmemb: c_int,
        table: *const c_uchar,
        endbyte: c_uint,
    ) -> c_int;
    pub fn sradixsort(
        base: *mut *const c_uchar,
        nmemb: c_int,
        table: *const c_uchar,
        endbyte: c_uint,
    ) -> c_int;

    // reallocf is missing on NetBSD and OpenBSD.
    #[cfg(not(any(target_os = "netbsd", target_os = "openbsd")))]
    pub fn reallocf(ptr: *mut c_void, size: size_t) -> *mut c_void;
    // reallocarray was added to Apple's libc at an unknown SDK revision
    // after the 11.0 deployment target Rust uses by default for macOS;
    // treat it as absent on every Apple platform.
    #[cfg(not(target_vendor = "apple"))]
    pub fn reallocarray(ptr: *mut c_void, nmemb: size_t, size: size_t) -> *mut c_void;
    // recallocarray and freezero originate in OpenBSD; libbsd ships them
    // on Linux, but FreeBSD, NetBSD, and macOS don't have them.
    #[cfg(any(target_os = "linux", target_os = "openbsd"))]
    pub fn recallocarray(
        ptr: *mut c_void,
        oldnmemb: size_t,
        nmemb: size_t,
        size: size_t,
    ) -> *mut c_void;
    #[cfg(any(target_os = "linux", target_os = "openbsd"))]
    pub fn freezero(ptr: *mut c_void, size: size_t);

    pub fn strtonum(
        nptr: *const c_char,
        minval: i64,
        maxval: i64,
        errstr: *mut *const c_char,
    ) -> i64;

    pub fn getbsize(headerlenp: *mut c_int, blocksizep: *mut c_long) -> *mut c_char;
}

// ---------------------------------------------------------------------------
// <bsd/inttypes.h>
// ---------------------------------------------------------------------------

// strtoi/strtou are NetBSD's checked integer parsers: like strtoimax and
// strtoumax, but clamped to [lo, hi] and reporting failure through
// `rstatus` (0, ECANCELED, EINVAL, ENOTSUP, or ERANGE) instead of errno.
// NetBSD's libc has them, and libbsd has exported them since 0.9.
// FreeBSD, OpenBSD, and Apple platforms do not.
//
// intmax_t/uintmax_t are 64 bits on every target either library supports.
#[cfg(any(target_os = "linux", target_os = "netbsd"))]
unsafe extern "C" {
    pub fn strtoi(
        nptr: *const c_char,
        endptr: *mut *mut c_char,
        base: c_int,
        lo: i64,
        hi: i64,
        rstatus: *mut c_int,
    ) -> i64;
    pub fn strtou(
        nptr: *const c_char,
        endptr: *mut *mut c_char,
        base: c_int,
        lo: u64,
        hi: u64,
        rstatus: *mut c_int,
    ) -> u64;
}

// ---------------------------------------------------------------------------
// <bsd/unistd.h>
// ---------------------------------------------------------------------------

unsafe extern "C" {
    pub static mut optreset: c_int;

    #[cfg(target_os = "linux")]
    pub fn bsd_getopt(argc: c_int, argv: *const *mut c_char, shortopts: *const c_char) -> c_int;

    pub fn getmode(set: *const c_void, mode: mode_t) -> mode_t;
    pub fn setmode(mode_str: *const c_char) -> *mut c_void;

    // closefrom is absent on Apple platforms (added only in macOS 13; gate
    // it out unconditionally rather than wire deployment-target detection).
    #[cfg(not(target_vendor = "apple"))]
    pub fn closefrom(lowfd: c_int);

    #[cfg(target_os = "linux")]
    pub fn setproctitle_init(argc: c_int, argv: *mut *mut c_char, envp: *mut *mut c_char);
    #[cfg(not(target_vendor = "apple"))]
    pub fn setproctitle(fmt: *const c_char, ...);

    pub fn getpeereid(s: c_int, euid: *mut uid_t, egid: *mut gid_t) -> c_int;
}

// ---------------------------------------------------------------------------
// <bsd/stdio.h>
// ---------------------------------------------------------------------------

unsafe extern "C" {
    // fmtcheck is absent on OpenBSD.
    #[cfg(not(target_os = "openbsd"))]
    pub fn fmtcheck(f1: *const c_char, f2: *const c_char) -> *const c_char;

    pub fn fgetln(fp: *mut FILE, lenp: *mut size_t) -> *mut c_char;

    pub fn funopen(
        cookie: *const c_void,
        readfn: Option<unsafe extern "C" fn(*mut c_void, *mut c_char, c_int) -> c_int>,
        writefn: Option<unsafe extern "C" fn(*mut c_void, *const c_char, c_int) -> c_int>,
        seekfn: Option<unsafe extern "C" fn(*mut c_void, off_t, c_int) -> off_t>,
        closefn: Option<unsafe extern "C" fn(*mut c_void) -> c_int>,
    ) -> *mut FILE;

    pub fn fpurge(fp: *mut FILE) -> c_int;
}

// ---------------------------------------------------------------------------
// <bsd/readpassphrase.h>
// ---------------------------------------------------------------------------

pub const RPP_ECHO_OFF: c_int = 0x00;
pub const RPP_ECHO_ON: c_int = 0x01;
pub const RPP_REQUIRE_TTY: c_int = 0x02;
pub const RPP_FORCELOWER: c_int = 0x04;
pub const RPP_FORCEUPPER: c_int = 0x08;
pub const RPP_SEVENBIT: c_int = 0x10;
pub const RPP_STDIN: c_int = 0x20;

// readpassphrase is missing on NetBSD.
#[cfg(not(target_os = "netbsd"))]
unsafe extern "C" {
    pub fn readpassphrase(
        prompt: *const c_char,
        buf: *mut c_char,
        bufsiz: size_t,
        flags: c_int,
    ) -> *mut c_char;
}

// On NetBSD there is no system readpassphrase to bind, so the
// `vendored-readpassphrase` feature (on by default) pulls in Todd C.
// Miller's ISC-licensed C implementation and re-exports it here, giving
// the same signature as the declaration above.  `size_t` is `usize` on
// every NetBSD target, so the two agree.
#[cfg(all(target_os = "netbsd", feature = "vendored-readpassphrase"))]
pub use tcm_readpassphrase_vendored::readpassphrase;

// ---------------------------------------------------------------------------
// <bsd/vis.h>
//
// The VIS_*/UNVIS_* numeric values, and the set of functions available,
// diverge sharply between the NetBSD-family vis(3) (NetBSD, FreeBSD,
// macOS, Linux/libbsd) and OpenBSD's smaller, older implementation.
// Everything in this block is gated accordingly.
// ---------------------------------------------------------------------------

// Constants common to every supported platform.
pub const VIS_OCTAL: c_int = 0x0001;
pub const VIS_CSTYLE: c_int = 0x0002;
pub const VIS_SP: c_int = 0x0004;
pub const VIS_TAB: c_int = 0x0008;
pub const VIS_NL: c_int = 0x0010;
pub const VIS_WHITE: c_int = VIS_SP | VIS_TAB | VIS_NL;
pub const VIS_SAFE: c_int = 0x0020;

pub const UNVIS_VALID: c_int = 1;
pub const UNVIS_VALIDPUSH: c_int = 2;
pub const UNVIS_NOCHAR: c_int = 3;
pub const UNVIS_SYNBAD: c_int = -1;
pub const UNVIS_ERROR: c_int = -2;

// NetBSD-family vis(3): NetBSD, FreeBSD, macOS, and Linux via libbsd.
#[cfg(not(target_os = "openbsd"))]
pub const VIS_DQ: c_int = 0x8000;
#[cfg(not(target_os = "openbsd"))]
pub const VIS_NOSLASH: c_int = 0x0040;
#[cfg(not(target_os = "openbsd"))]
pub const VIS_HTTP1808: c_int = 0x0080;
#[cfg(not(target_os = "openbsd"))]
pub const VIS_HTTPSTYLE: c_int = 0x0080;
#[cfg(not(target_os = "openbsd"))]
pub const VIS_MIMESTYLE: c_int = 0x0100;
#[cfg(not(target_os = "openbsd"))]
pub const VIS_HTTP1866: c_int = 0x0200;
#[cfg(not(target_os = "openbsd"))]
pub const VIS_NOESCAPE: c_int = 0x0400;
#[cfg(not(target_os = "openbsd"))]
pub const VIS_GLOB: c_int = 0x1000;
#[cfg(not(target_os = "openbsd"))]
pub const VIS_SHELL: c_int = 0x2000;
#[cfg(not(target_os = "openbsd"))]
pub const VIS_META: c_int = VIS_WHITE | VIS_GLOB | VIS_SHELL;
#[cfg(not(target_os = "openbsd"))]
pub const VIS_NOLOCALE: c_int = 0x4000;
#[cfg(not(target_os = "openbsd"))]
pub const UNVIS_END: c_int = 0x0800;

// OpenBSD's vis(3) has different numeric values and a smaller flag set.
#[cfg(target_os = "openbsd")]
pub const VIS_DQ: c_int = 0x0200;
#[cfg(target_os = "openbsd")]
pub const VIS_NOSLASH: c_int = 0x0040;
#[cfg(target_os = "openbsd")]
pub const VIS_GLOB: c_int = 0x0100;
#[cfg(target_os = "openbsd")]
pub const VIS_ALL: c_int = 0x0400;
#[cfg(target_os = "openbsd")]
pub const UNVIS_END: c_int = 1;

// Functions present on every supported vis(3) implementation.
unsafe extern "C" {
    pub fn vis(dst: *mut c_char, c: c_int, flag: c_int, nextc: c_int) -> *mut c_char;
    pub fn strvis(dst: *mut c_char, src: *const c_char, flag: c_int) -> c_int;
    pub fn stravis(dst: *mut *mut c_char, src: *const c_char, flag: c_int) -> c_int;
    pub fn strvisx(dst: *mut c_char, src: *const c_char, len: size_t, flag: c_int) -> c_int;
    pub fn strunvis(dst: *mut c_char, src: *const c_char) -> c_int;
    pub fn unvis(cp: *mut c_char, c: c_int, apts: *mut c_int, flag: c_int) -> c_int;
}

// strnvis / strnunvis split into two parameter-order conventions:
//
// * "OpenBSD order"   (dst, src, dlen[, flag])
//      - OpenBSD's native libc.
//      - Linux/libbsd: libbsd's <vis.h> #define-redirects C callers to
//        `strnvis_netbsd`, but the unversioned export — which is what
//        a Rust `extern` block binds — keeps the OpenBSD signature.
//        (We rely on this deliberately.)
// * "NetBSD order"    (dst, dlen, src[, flag])
//      - NetBSD (origin of the convention).
//      - FreeBSD (imported NetBSD's libc-vis verbatim).
//      - macOS (also derived from NetBSD's libc-vis).
//
// Getting this wrong is silent UB: a wrongly-ordered `size_t` is read
// as a pointer.  Keep the cfgs and the link-test cfgs in lib.rs in sync.
#[cfg(any(target_os = "linux", target_os = "openbsd"))]
unsafe extern "C" {
    pub fn strnvis(dst: *mut c_char, src: *const c_char, dlen: size_t, flag: c_int) -> c_int;
    pub fn strnunvis(dst: *mut c_char, src: *const c_char, dlen: size_t) -> ssize_t;
}
#[cfg(any(target_vendor = "apple", target_os = "netbsd", target_os = "freebsd"))]
unsafe extern "C" {
    pub fn strnvis(dst: *mut c_char, dlen: size_t, src: *const c_char, flag: c_int) -> c_int;
    pub fn strnunvis(dst: *mut c_char, dlen: size_t, src: *const c_char) -> c_int;
}

// "Extended" vis(3) functions added by NetBSD and shipped on
// NetBSD, FreeBSD, macOS, and Linux/libbsd.  OpenBSD does not have them.
#[cfg(not(target_os = "openbsd"))]
unsafe extern "C" {
    pub fn nvis(dst: *mut c_char, dlen: size_t, c: c_int, flag: c_int, nextc: c_int)
    -> *mut c_char;

    pub fn svis(
        dst: *mut c_char,
        c: c_int,
        flag: c_int,
        nextc: c_int,
        extra: *const c_char,
    ) -> *mut c_char;
    pub fn snvis(
        dst: *mut c_char,
        dlen: size_t,
        c: c_int,
        flag: c_int,
        nextc: c_int,
        extra: *const c_char,
    ) -> *mut c_char;

    pub fn strsvis(
        dst: *mut c_char,
        src: *const c_char,
        flag: c_int,
        extra: *const c_char,
    ) -> c_int;
    pub fn strsnvis(
        dst: *mut c_char,
        dlen: size_t,
        src: *const c_char,
        flag: c_int,
        extra: *const c_char,
    ) -> c_int;

    pub fn strnvisx(
        dst: *mut c_char,
        dlen: size_t,
        src: *const c_char,
        len: size_t,
        flag: c_int,
    ) -> c_int;
    pub fn strenvisx(
        dst: *mut c_char,
        dlen: size_t,
        src: *const c_char,
        len: size_t,
        flag: c_int,
        cerr_ptr: *mut c_int,
    ) -> c_int;

    pub fn strsvisx(
        dst: *mut c_char,
        src: *const c_char,
        len: size_t,
        flag: c_int,
        extra: *const c_char,
    ) -> c_int;
    pub fn strsnvisx(
        dst: *mut c_char,
        dlen: size_t,
        src: *const c_char,
        len: size_t,
        flag: c_int,
        extra: *const c_char,
    ) -> c_int;
    pub fn strsenvisx(
        dst: *mut c_char,
        dlen: size_t,
        src: *const c_char,
        len: size_t,
        flag: c_int,
        extra: *const c_char,
        cerr_ptr: *mut c_int,
    ) -> c_int;

    pub fn strunvisx(dst: *mut c_char, src: *const c_char, flag: c_int) -> c_int;
    pub fn strnunvisx(dst: *mut c_char, dlen: size_t, src: *const c_char, flag: c_int) -> c_int;
}

// ---------------------------------------------------------------------------
// <bsd/libutil.h>
// ---------------------------------------------------------------------------

#[cfg(any(target_os = "linux", target_os = "freebsd", target_os = "netbsd"))]
pub const HN_DECIMAL: c_int = 0x01;
#[cfg(any(target_os = "linux", target_os = "freebsd", target_os = "netbsd"))]
pub const HN_NOSPACE: c_int = 0x02;
#[cfg(any(target_os = "linux", target_os = "freebsd", target_os = "netbsd"))]
pub const HN_B: c_int = 0x04;
#[cfg(any(target_os = "linux", target_os = "freebsd", target_os = "netbsd"))]
pub const HN_DIVISOR_1000: c_int = 0x08;
#[cfg(any(target_os = "linux", target_os = "freebsd", target_os = "netbsd"))]
pub const HN_IEC_PREFIXES: c_int = 0x10;
#[cfg(any(target_os = "linux", target_os = "freebsd", target_os = "netbsd"))]
pub const HN_GETSCALE: c_int = 0x10;
#[cfg(any(target_os = "linux", target_os = "freebsd", target_os = "netbsd"))]
pub const HN_AUTOSCALE: c_int = 0x20;

pub const FPARSELN_UNESCESC: c_int = 0x01;
pub const FPARSELN_UNESCCONT: c_int = 0x02;
pub const FPARSELN_UNESCCOMM: c_int = 0x04;
pub const FPARSELN_UNESCREST: c_int = 0x08;
pub const FPARSELN_UNESCALL: c_int = 0x0f;

#[cfg(any(target_os = "linux", target_os = "freebsd"))]
#[repr(C)]
pub struct pidfh {
    _opaque: [u8; 0],
}

#[cfg(any(target_os = "linux", target_os = "freebsd", target_os = "netbsd"))]
unsafe extern "C" {
    pub fn humanize_number(
        buf: *mut c_char,
        len: size_t,
        bytes: i64,
        suffix: *const c_char,
        scale: c_int,
        flags: c_int,
    ) -> c_int;
}

// expand_number is missing on NetBSD.
#[cfg(any(target_os = "linux", target_os = "freebsd"))]
unsafe extern "C" {
    pub fn expand_number(buf: *const c_char, num: *mut u64) -> c_int;
}

// NetBSD's pidfile(3) is a different one-function API; the FreeBSD-style
// pidfile_* family is only present on FreeBSD and Linux/libbsd.
#[cfg(any(target_os = "linux", target_os = "freebsd"))]
unsafe extern "C" {
    pub fn pidfile_open(path: *const c_char, mode: mode_t, pidptr: *mut pid_t) -> *mut pidfh;
    pub fn pidfile_fileno(pfh: *const pidfh) -> c_int;
    pub fn pidfile_write(pfh: *mut pidfh) -> c_int;
    pub fn pidfile_close(pfh: *mut pidfh) -> c_int;
    pub fn pidfile_remove(pfh: *mut pidfh) -> c_int;
}

// flopen/flopenat are FreeBSD-specific; not available on NetBSD.
#[cfg(any(target_os = "linux", target_os = "freebsd"))]
unsafe extern "C" {
    pub fn flopen(path: *const c_char, flags: c_int, ...) -> c_int;
    pub fn flopenat(dirfd: c_int, path: *const c_char, flags: c_int, ...) -> c_int;
}

unsafe extern "C" {
    pub fn fparseln(
        fp: *mut FILE,
        size: *mut size_t,
        lineno: *mut size_t,
        delim: *const [c_char; 3],
        flags: c_int,
    ) -> *mut c_char;
}

// ---------------------------------------------------------------------------
// <bsd/nlist.h>
// ---------------------------------------------------------------------------

// On Apple platforms, struct nlist has a different layout (Mach-O format).
// OpenBSD removed nlist(3) from libc entirely.
#[cfg(not(any(target_vendor = "apple", target_os = "openbsd")))]
#[repr(C)]
pub struct nlist {
    pub n_name: *mut c_char,
    pub n_type: u8,
    pub n_other: c_char,
    pub n_desc: i16,
    pub n_value: c_ulong,
}

pub use core::ffi::c_ulong;

pub const N_UNDF: u8 = 0x00;
pub const N_ABS: u8 = 0x02;
pub const N_TEXT: u8 = 0x04;
pub const N_DATA: u8 = 0x06;
pub const N_BSS: u8 = 0x08;
pub const N_INDR: u8 = 0x0a;
pub const N_SIZE: u8 = 0x0c;
pub const N_COMM: u8 = 0x12;
pub const N_SETA: u8 = 0x14;
pub const N_SETT: u8 = 0x16;
pub const N_SETD: u8 = 0x18;
pub const N_SETB: u8 = 0x1a;
pub const N_SETV: u8 = 0x1c;
pub const N_FN: u8 = 0x1e;
pub const N_WARN: u8 = 0x1e;
pub const N_EXT: u8 = 0x01;
pub const N_TYPE: u8 = 0x1e;
pub const N_STAB: u8 = 0xe0;

#[cfg(not(any(target_vendor = "apple", target_os = "openbsd")))]
unsafe extern "C" {
    pub fn nlist(filename: *const c_char, list: *mut nlist) -> c_int;
}

// ---------------------------------------------------------------------------
// <bsd/stringlist.h> — not present on OpenBSD.
// ---------------------------------------------------------------------------

#[cfg(not(target_os = "openbsd"))]
#[repr(C)]
pub struct StringList {
    pub sl_str: *mut *mut c_char,
    pub sl_max: size_t,
    pub sl_cur: size_t,
}

#[cfg(not(target_os = "openbsd"))]
unsafe extern "C" {
    pub fn sl_init() -> *mut StringList;
    pub fn sl_add(sl: *mut StringList, item: *mut c_char) -> c_int;
    pub fn sl_free(sl: *mut StringList, freel: c_int);
    pub fn sl_find(sl: *mut StringList, name: *const c_char) -> *mut c_char;
}

// sl_delete is declared in libbsd's <stringlist.h> but isn't exported from
// libbsd's shared library, and FreeBSD's libc doesn't ship it either.
// macOS hasn't been verified; binding only NetBSD until proven elsewhere.
#[cfg(target_os = "netbsd")]
unsafe extern "C" {
    pub fn sl_delete(sl: *mut StringList, name: *const c_char, freel: c_int) -> c_int;
}

// ---------------------------------------------------------------------------
// <bsd/timeconv.h>
// ---------------------------------------------------------------------------

#[cfg(target_os = "linux")]
unsafe extern "C" {
    #[link_name = "_time32_to_time"]
    pub fn time32_to_time(t32: i32) -> libc::time_t;
    #[link_name = "_time_to_time32"]
    pub fn time_to_time32(t: libc::time_t) -> i32;
    #[link_name = "_time64_to_time"]
    pub fn time64_to_time(t64: i64) -> libc::time_t;
    #[link_name = "_time_to_time64"]
    pub fn time_to_time64(t: libc::time_t) -> i64;
    #[link_name = "_time_to_long"]
    pub fn time_to_long(t: libc::time_t) -> c_long;
    #[link_name = "_long_to_time"]
    pub fn long_to_time(tlong: c_long) -> libc::time_t;
    #[link_name = "_time_to_int"]
    pub fn time_to_int(t: libc::time_t) -> c_int;
    #[link_name = "_int_to_time"]
    pub fn int_to_time(tint: c_int) -> libc::time_t;
}

// ---------------------------------------------------------------------------
// <bsd/err.h>
//
// libbsd's <err.h> adds warnc, vwarnc, errc, and verrc to the warn/err
// family that glibc and musl already provide.  vwarnc and verrc take a
// `va_list`, which stable Rust cannot pass, so only the variadic forms
// are bound.
// ---------------------------------------------------------------------------

unsafe extern "C" {
    pub fn warnc(code: c_int, format: *const c_char, ...);
    pub fn errc(status: c_int, code: c_int, format: *const c_char, ...) -> !;
}

// ---------------------------------------------------------------------------
// <bsd/wchar.h>
// ---------------------------------------------------------------------------

unsafe extern "C" {
    pub fn wcslcat(dst: *mut libc::wchar_t, src: *const libc::wchar_t, size: size_t) -> size_t;
    pub fn wcslcpy(dst: *mut libc::wchar_t, src: *const libc::wchar_t, size: size_t) -> size_t;
}

// fgetwln is absent on OpenBSD.
#[cfg(not(target_os = "openbsd"))]
unsafe extern "C" {
    pub fn fgetwln(stream: *mut FILE, len: *mut size_t) -> *mut libc::wchar_t;
}

// ---------------------------------------------------------------------------
// <bsd/grp.h>
// ---------------------------------------------------------------------------

unsafe extern "C" {
    // gid_from_group is missing on Apple platforms.
    #[cfg(not(target_vendor = "apple"))]
    pub fn gid_from_group(name: *const c_char, gid: *mut gid_t) -> c_int;
    pub fn group_from_gid(gid: gid_t, nosuchgroup: c_int) -> *const c_char;
}

// ---------------------------------------------------------------------------
// <bsd/pwd.h>
// ---------------------------------------------------------------------------

unsafe extern "C" {
    // uid_from_user is missing on Apple platforms.
    #[cfg(not(target_vendor = "apple"))]
    pub fn uid_from_user(name: *const c_char, uid: *mut uid_t) -> c_int;
    pub fn user_from_uid(uid: uid_t, nosuchuser: c_int) -> *const c_char;
}

// ---------------------------------------------------------------------------
// Misc functions found in libbsd without a dedicated header
// ---------------------------------------------------------------------------

unsafe extern "C" {
    pub fn inet_net_pton(af: c_int, src: *const c_char, dst: *mut c_void, size: size_t) -> c_int;
}
