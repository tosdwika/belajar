-- Satu baris = satu latihan yang sudah pernah lulus. Waktu yang disimpan adalah kelulusan pertama.
CREATE TABLE exercise_progress (
    exercise_id TEXT PRIMARY KEY NOT NULL,
    passed_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP
);
