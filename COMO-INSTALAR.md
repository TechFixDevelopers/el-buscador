# Como instalar elBuscador

Este documento es para quien recibe el programa y quiere usarlo en su Windows.
Son **5 pasos**, toma menos de 5 minutos.

---

## Que necesitas

- Windows 10 (build 1809 o posterior) o Windows 11
- Tener la carpeta `elbuscador` con los 3 archivos (el .cmd, el .ps1 y el .exe). Si los recibiste en un .zip, descomprimilos primero.

---

## Paso 1 — Ubicar los archivos

Tenes que tener estos 3 archivos **JUNTOS** en una misma carpeta:

- `Instalar-elBuscador.cmd`
- `installer-wrapper.ps1`
- `elbuscador_0.1.0_x64-setup.exe`

Cualquier carpeta sirve (Escritorio, Descargas, lo que quieras). Lo que NO podes hacer es separarlos — los tres tienen que estar juntos.

---

## Paso 2 — Doble click en `Instalar-elBuscador.cmd`

Ese es el unico archivo que vas a ejecutar. Los otros dos los usa el .cmd automaticamente.

Va a aparecer una ventana azul / gris de Windows **UAC** preguntando "Quieres permitir que esta app haga cambios en tu equipo?" — **decile SI**.

Esto es normal: el script necesita permiso de administrador para agregar una excepcion en Windows Defender (ver mas abajo el por que).

---

## Paso 3 — Ver la consola negra

Despues del UAC vas a ver una ventana de consola negra que muestra algo asi:

```
============================================
  elBuscador - Preparando la instalacion
============================================

Agregando exclusiones de Windows Defender...
  [OK] Carpeta excluida : C:\Users\...\AppData\Local\elbuscador
  [OK] Proceso excluido : ...\elbuscador_0.1.0_x64-setup.exe
  [OK] Proceso excluido : ...\elbuscador.exe

Lanzando instalador NSIS de elBuscador...
```

Si todos los renglones dicen `[OK]`, todo bien. Si aparece `[!!]` en alguno, sacame foto / mensaje con lo que dice.

---

## Paso 4 — Pasar el aviso de Windows "Windows protegio tu PC"

El instalador empieza, y Windows te muestra una pantalla AZUL que dice **"Windows protegio tu PC"** — esto es porque el programa no tiene un certificado de empresa grande pagado. NO es un virus.

Que haces:
1. Hace click en el link chiquito **"Mas informacion"** (abajo del titulo).
2. Aparece un boton nuevo: **"Ejecutar de todas formas"**.
3. Hace click ahi.

---

## Paso 5 — Seguir el wizard del instalador

Ahora aparece el instalador en español de elBuscador. **Dale siguiente a todo** hasta que aparezca "Instalar" — hacelo.

Puede tardar entre 30 segundos y 2 minutos. En el medio puede instalar otro programa llamado **Everything** (es el motor de busqueda que elBuscador necesita). Eso es normal — no te asustes si la consola dice "Instalando Everything".

Cuando termina, vas a ver **"Instalacion completa"** / **"Finalizar"**. Dale.

Vas a volver a la consola negra, que dice **"elBuscador instalado correctamente"** y **"Para abrirlo, presiona Alt + Espacio"**.

Dale **Enter** para cerrar la consola.

---

## Como usarlo

elBuscador **no aparece en el Escritorio ni en el Menu Inicio**. Vive en segundo plano, esperando que le pidas algo.

**Para abrirlo**:
- Apreta **`Alt + Espacio`** (las dos teclas al mismo tiempo)

Va a aparecer una ventana chiquita en el medio de la pantalla con un cuadro de busqueda.

- **Escribi** lo que buscas (por ejemplo: `informe`, `factura`, `calc`, el nombre de un archivo, el nombre de una app)
- Los resultados aparecen al instante.
- Usa las **flechas arriba/abajo** para elegir cual.
- Apreta **Enter** para abrirlo.
- Apreta **Escape** para cerrar la ventana sin abrir nada.

Cuando apretas Enter, la ventana se oculta sola y se abre el archivo o la app que elegiste.

---

## Notas

- elBuscador **arranca solo** cada vez que prendes la compu. No hace falta abrirlo manualmente.
- El icono de elBuscador vive en la **bandeja del sistema** (abajo a la derecha junto al reloj — tal vez tengas que hacer click en la flechita "^" para ver iconos ocultos).
- Click derecho en el icono → **"Salir"** si alguna vez queres cerrarlo.

---

## Desinstalar

Si algun dia queres sacarlo:

1. **Inicio** → **Configuracion** → **Aplicaciones** → **Aplicaciones instaladas**
2. Buscas `elbuscador` en la lista.
3. Click en los **tres puntitos** → **Desinstalar**.

**Nota**: el desinstalador NO saca a Everything (el otro programa). Si tampoco lo queres, lo desinstalas por separado desde la misma lista buscando `Everything`.

---

## Problemas frecuentes

**Aprieto Alt + Espacio y no pasa nada**

Otra app puede estar usando ese atajo. elBuscador prueba automaticamente con estos otros (en orden) si el primero falla:

1. `Alt + Espacio`
2. `Ctrl + Espacio`
3. `Windows + Shift + Espacio`

Proba los tres. El que funcione es el que te va a tocar.

**Aparece la ventana pero solo me encuentra aplicaciones, no archivos**

Quiere decir que Everything (el motor de busqueda) no esta corriendo correctamente.

- Apreta **`Win + R`** y escribi `"C:\Program Files\Everything\Everything.exe"` → Enter.
- Deberias ver aparecer un nuevo icono en la bandeja del sistema (una lupa violeta).
- Volve a abrir elBuscador con `Alt + Espacio` y tipea algo — ahora tienen que salir archivos.

Si aun asi no anda, avisale al que te paso el programa.

**La consola negra dice `[!!]` en alguna linea**

Alguna excepcion de Defender no se pudo agregar. Sacame foto o copia el texto y pasamelo. El programa puede seguir funcionando de todas formas pero puede haber problemas con Windows Defender en el futuro.
