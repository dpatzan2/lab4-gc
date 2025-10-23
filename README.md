# Nave (Lab 4)


## Requisitos
- Rust + Cargo

## Ejecución

```bash
cargo run --release
```

## Controles
- S: guardar `screenshot.png`
- ESC: salir

## Evidencia 

<img width="800" height="800" alt="screenshot" src="https://github.com/user-attachments/assets/e78ba3be-8a67-4a65-b329-b823af4ac5f1" />


## Estructura
```
assets/
	models/SpaceShip.obj
src/
	main.rs          # bucle principal, viewport y draw de triángulos
	obj.rs           # lector de OBJ (tobj)
	triangle.rs      # rasterización por baricéntricas
	framebuffer.rs   # color buffer + z-buffer
	color.rs, vertex.rs
```

