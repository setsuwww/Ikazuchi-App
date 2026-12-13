# Jalankan semua test
cargo test

# Jalankan test berdasarkan nama
cargo test minifies_css

# Tampilkan println! dari test
cargo test -- --nocapture

# Jalankan satu test dengan output detail
cargo test minifies_javascript -- --nocapture
