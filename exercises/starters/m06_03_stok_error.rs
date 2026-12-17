// # Error stok
//
// `ambil` mengambil barang dari stok dan mengembalikan sisa stok.
//
// Tugasmu:
//
// 1. Beri varian `StokKurang` pesan `#[error("stok kurang: sisa {sisa}")]`.
// 2. Kalau `jumlah` lebih besar dari `stok`, kembalikan `Err(StokError::StokKurang { sisa: stok })`, jangan sampai panik.

use thiserror::Error;

#[derive(Debug, Error, PartialEq)]
enum StokError {
    #[error("jumlah harus lebih dari 0")]
    JumlahNol,
    StokKurang { sisa: u32 },
}

fn ambil(stok: u32, jumlah: u32) -> Result<u32, StokError> {
    if jumlah == 0 {
        return Err(StokError::JumlahNol);
    }
    Ok(stok - jumlah)
}
