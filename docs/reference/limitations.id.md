# Keterbatasan yang diketahui

Simple Seismic Viewer berfokus pada visualisasi dan QC baca-saja yang cepat dan andal. Berikut adalah hal-hal yang sengaja **tidak** dilakukannya saat ini:

- **Penampil baca-saja (tanpa penyuntingan/ekspor SEG-Y):** Berkas seismik asli Anda tidak pernah diubah di disk. Perubahan di *Header / Struktur* (`Terapkan Perubahan Header`), AGC, dan filter bandpass hanya diterapkan di memori untuk tampilan dan QC.
- **Tanpa picking horizon, interpretasi sesar, atau tampilan log sumur:** Untuk interpretasi struktural penuh dan alur kerja ikat sumur (well-tie), gunakan perangkat lunak interpretasi khusus setelah QC cepat di sini.
- **Kode sampel SEG-Y lawas `4`, `7`, dan `15`:** Format fixed-point dengan gain (`4`) dan integer 24-bit (`7`, `15`) tidak didukung. Semua format standar Rev 1 dan Rev 2 (`1`, `2`, `3`, `5`, `6`, `8`, `9`, `10`, `11`, `12`, `16`) didukung baik dalam Big-endian maupun Little-endian.
- **Trace panjang variabel & extended textual header variabel (`-1`):** Berkas SEG-Y dengan panjang trace variabel (`fixed_length_flag = 0`) atau jumlah extended textual header yang tidak ditentukan (`-1` diakhiri dengan `((SEG: EndText))`) belum didukung.
- **Kecepatan irisan waktu pada SEG-Y jarak jauh:** Karena SEG-Y menyimpan trace secara berurutan, membaca Irisan Waktu horizontal melalui SSH atau S3 menyentuh setiap trace di dalam kubus. Untuk pengirisan waktu interaktif yang cepat melalui jaringan, konversi atau simpan kubus dalam format **Zarr** atau **MDIO**.
- **Ekspor PNG interaktif:** Gunakan alat tangkapan layar OS Anda (atau flag CLI skrip `--screenshot` untuk alur kerja otomatis).
