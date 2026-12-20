// ROT -->
//! Sumber `content://` dari penyedia isi Android. Alamat begini bukan berkas biasa dan bukan
//! server: hanya sisi Android yang bisa membukanya, lewat izin per-URI yang diberikan aplikasi
//! pengirim (Rout Gram menyerahkan berkas Telegram-nya begini). Aplikasi menyuntikkan [`Opener`]
//! sekali saat mulai ([`set`]); engine memintanya nama, ukuran, dan satu deskriptor baca untuk
//! setiap bagian yang diunduh. Deskriptornya bisa dibaca pada offset mana pun (`pread`), jadi
//! setiap koneksi mengambil bagiannya sendiri tanpa saling menunggu.
// ROT <--

use std::fs::File;
use std::io;
use std::sync::{Arc, OnceLock};

use url::Url;

// ROT -->
/// Satu alamat `content://` yang siap dibaca.
pub trait Source: Send + Sync + 'static {
    /// Nama berkasnya menurut penyedianya.
    fn name(&self) -> &str;
    /// Ukurannya, diketahui sebelum satu byte pun dibaca.
    fn size(&self) -> u64;
    /// Deskriptor baca yang baru, dibaca dari offset mana pun.
    fn open(&self) -> io::Result<File>;
    /// Dikatakan kepada penyedianya saat unduhannya mulai, dijeda, atau selesai ([`Say`]).
    /// Bawaannya diam: penyedia yang tidak menyiapkan apa-apa tidak perlu tahu.
    fn said(&self, _what: Say) {}
}

/// Apa yang engine katakan kepada penyedianya saat unduhannya berubah keadaan: kata yang
/// dipahami sisi Rout Gram (`MediaStreamingProvider.call`, diteruskan `ContentSources.kt`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Say {
    /// Unduhannya mulai (atau lanjut): pengiriman byte dari sisi sana boleh jalan.
    Resume,
    /// Dijeda: pembacaan yang sedang menunggu byte dibatalkan.
    Pause,
    /// Selesai: salinan yang sisi sana siapkan tidak dipakai lagi.
    Completed,
}

impl Say {
    /// Kata yang dikirim ke penyedianya.
    pub fn word(self) -> &'static str {
        match self {
            Say::Resume => "resume",
            Say::Pause => "pause",
            Say::Completed => "completed",
        }
    }
}

/// Pembuat [`Source`] untuk sebuah alamat, disuntikkan sisi Android.
pub type Opener = Box<dyn Fn(&str) -> Result<Arc<dyn Source>, String> + Send + Sync>;

static OPENER: OnceLock<Opener> = OnceLock::new();

/// Pembuat sumber untuk proses ini, diberikan sekali sebelum unduhan apa pun mulai. False bila
/// sudah ada yang lebih dulu (yang pertama tetap dipakai).
pub fn set(opener: Opener) -> bool {
    OPENER.set(opener).is_ok()
}

/// Whether the address is served by a content provider of the phone.
pub fn is_content(url: &Url) -> bool {
    url.scheme() == "content"
}

/// Sumber untuk `url`, atau None bila alamatnya bukan `content://`. Yang gagal dibuka dibawa
/// sebagai alasan, bukan hilang, supaya antarmuka bisa mengatakannya.
pub fn source(url: &Url) -> Option<Result<Arc<dyn Source>, String>> {
    if !is_content(url) {
        return None;
    }
    Some(match OPENER.get() {
        Some(opener) => opener(url.as_str()),
        None => Err("nothing here serves content:// addresses".into()),
    })
}
// ROT <--
