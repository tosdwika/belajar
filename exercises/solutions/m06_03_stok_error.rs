use thiserror::Error;

#[derive(Debug, Error, PartialEq)]
enum StokError {
    #[error("jumlah harus lebih dari 0")]
    JumlahNol,
    #[error("stok kurang: sisa {sisa}")]
    StokKurang { sisa: u32 },
}

fn ambil(stok: u32, jumlah: u32) -> Result<u32, StokError> {
    if jumlah == 0 {
        return Err(StokError::JumlahNol);
    }
    if jumlah > stok {
        return Err(StokError::StokKurang { sisa: stok });
    }
    Ok(stok - jumlah)
}
