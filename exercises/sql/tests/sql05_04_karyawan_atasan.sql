SELECT k.nama AS karyawan, a.nama AS atasan FROM karyawan k LEFT JOIN karyawan a ON a.id = k.atasan_id ORDER BY k.id;
