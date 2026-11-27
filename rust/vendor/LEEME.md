# Crates parcheadas

## gpui-pre-windows 0.3.14

Copia de la crate publicada con un único cambio en `src/direct_write.rs`
(buscar «Todo:»): el texto en gris se rasteriza con la textura ClearType 3×1
de DirectWrite y se promedian los tres subpíxeles, como hace Skia en Flutter.
La textura en gris de DirectWrite (`ALIASED_1x1`) tiene muy pocos niveles y a
100 % de escala deja los bordes de las letras en escalera.

Se enlaza desde `[patch.crates-io]` en `rust/Cargo.toml`. Al subir de versión
gpui, volver a copiar la crate nueva y repetir el cambio.
