# Harmonicon — Español (es-ES) UI strings.
#
# Mantén las claves sincronizadas con assets/locales/en-US/main/ui.ftl.

app-title = Harmonicon
app-title-instrument = Harmonicon para {$instrument}

# Menú principal
menu-play = Jugar
menu-instrument = Instrumento: {$instrument}
instrument-select-title = Elige el instrumento
instrument-select-help = Elige lo que tocas. Las canciones, las lecciones, el Entrenador de Notas y el Editor de Canciones lo usan; vuelve aquí para cambiarlo.
lesson-instrument-loading = Cargando lecciones…
menu-options = Opciones
menu-help = Ayuda
menu-credits = Créditos
menu-tutorial = Tutorial
menu-quit = Salir

# Menú de juego
play-song = Tocar Canción
menu-create-song = Crear Canción
jam-session = Sesión Jam
bending-trainer = Entrenador de Bends
note-trainer = Entrenador de Notas
note-trainer-guitar = Guitarra
note-trainer-guitar-title = Entrenador de Notas — Guitarra
note-trainer-flute = Flauta
note-trainer-piano = Piano
note-trainer-piano-title = Entrenador de Notas — Piano
note-trainer-flute-title = Entrenador de Notas — Flauta
note-trainer-kind-register-flute = Octavas
note-trainer-kind-position-flute = Digitaciones alternativas
note-trainer-flute-target = Toca {$note}
note-trainer-flute-register = Digita {$start} y sopla más rápido para saltar a {$note} con las mismas llaves
note-trainer-flute-position-standard = Toca {$note} con su digitación estándar
note-trainer-flute-position = Toca {$note} con la digitación alternativa {$alternate}
note-trainer-kind-target = Notas
note-trainer-kind-glide = Bends
note-trainer-kind-register = Armónicos
note-trainer-kind-position = Posiciones
note-trainer-target = Cuerda {$string} ({$open}), traste {$fret}: toca {$note}
note-trainer-glide-half = Cuerda {$string} ({$open}), traste {$fret}: sube {$start} medio tono hasta {$note}
note-trainer-glide-whole = Cuerda {$string} ({$open}), traste {$fret}: sube {$start} un tono hasta {$note}
note-trainer-register = Cuerda {$string} ({$open}): rózala sobre el traste {$fret} para el armónico {$note}
note-trainer-position = Encuentra {$note} en la cuerda {$string} ({$open})
note-trainer-listening = Escuchando…
note-trainer-start = Esa es la nota de partida — sigue
note-trainer-gliding = Bend: {$percent}% del camino
note-trainer-holding = En el objetivo, {$cents} cents — mantenla
note-trainer-close = {$cents} cents — casi
note-trainer-elsewhere = Eso es {$heard}, no {$note}
note-trainer-landed = ¡Conseguido! Siguiente: {$note}
note-trainer-previous = ‹ Anterior
note-trainer-next = Siguiente ›
note-trainer-listen = Escuchar
note-trainer-count = Conseguidos {$landed} · ejercicio {$index} de {$total}

# Submenú de Sesión Jam
jam-session-pick-song = Elegir una Canción
jam-generate = Generar Jam

# Menú de Ayuda
help-about-title = Ayuda
help-documentation = Documentación
help-docs-not-found = La documentación aún no se ha generado localmente — ejecuta `mdbook build` en docs/book/.

# Selección de modo
select-mode = Vista de juego

# Generar Jam (base sintetizada, sin necesidad de una canción)
jam-generate-title = Generar una Base de Jam
jam-generate-start = Empezar la Jam
jam-generate-preparing = Preparando la banda…
progression-standard = Estándar
progression-quick-change = Quick Change
progression-minor-blues = Blues menor
progression-jazz-blues = Jazz Blues
position-1st = 1.ª
position-2nd = 2.ª
position-3rd = 3.ª
position-4th = 4.ª
position-5th = 5.ª
position-12th = 12.ª
scale-1st-position = 1.ª posición
scale-2nd-position = 2.ª posición
scale-3rd-position = 3.ª posición
scale-major-scale = Escala mayor
scale-minor-pentatonic = Pentatónica menor
scale-country-scale = Escala country
genre-blues = Blues
genre-jazz = Jazz
genre-rock = Rock
genre-reggae = Reggae
genre-country = Country
jam-generate-key = Tono
jam-generate-tempo = Tempo
jam-generate-progression = Progresión
jam-generate-position = Posición
jam-generate-scale = Escala
jam-generate-genre = Género
jam-generate-energy = Energía de la banda
band-energy-low = Baja
band-energy-medium = Media
band-energy-high = Alta

# Descarga inicial de los paquetes de lecciones y canciones
sync-title = Obteniendo lecciones y canciones
sync-in-progress = Harmonicon está descargando sus lecciones y canciones. El juego empezará en cuanto estén listas.
sync-repo-downloading = Descargando {$name}
sync-repo-failed = No se pudo descargar {$name}: {$error}
sync-retry = Reintentar
sync-quit = Salir

# Opciones → Lecciones y canciones (repositorios de contenido)
content-title = Lecciones y canciones
content-subtitle = Las lecciones y canciones vienen de repositorios git, que Harmonicon actualiza cuando se lo pides.
content-back-tooltip = Volver a Opciones
content-check-updates = Buscar actualizaciones
content-songs = Canciones
content-lessons = Lecciones
content-empty = Ningún repositorio.
content-add = Añadir
content-add-hint = Dirección del repositorio o carpeta:
content-add-invalid = "{$input}" no es una dirección de repositorio git (https o ssh) ni una carpeta de este ordenador.
content-add-duplicate = Ese repositorio ya está en la lista.
content-trust-note = Las lecciones y canciones son solo datos, nunca programas, pero añade solo repositorios de confianza.
content-update = Actualizar
content-download = Descargar
content-remove = Quitar
content-confirm-update = ¿Actualizar {$name} a su última versión?
content-confirm-remove = ¿Quitar {$name}? Se borran sus archivos descargados; tu progreso se conserva.
content-status-downloading = Descargando
content-status-download-failed = No se pudo descargar: {$error}
content-status-not-installed = No descargado
content-status-unusable = No se puede usar: {$reason}
content-status-local = Versión {$version}, una carpeta de este ordenador
content-status-checking = Versión {$version}, buscando actualizaciones
content-status-up-to-date = Versión {$version}, al día
content-status-update-available = Versión {$version}, hay una actualización disponible
content-status-check-failed = Versión {$version}, no se pudieron buscar actualizaciones: {$error}
content-status-installed = Versión {$version}
sync-failed = Harmonicon no pudo descargar sus lecciones y canciones.

# Créditos
credits-back-to-menu = Volver al Menú

# Selección de canción / artista
select-artist = Seleccionar Canción
circle-of-fifths-harp-label = armónica
artist-song-count-one = {$n} canción
artist-song-count-many = {$n} canciones
select-song = Seleccionar Canción
song-search = Buscar
song-sort-band = Banda
song-sort-difficulty = Dificultad
song-sort-name = Nombre de canción
song-sort-genre = Género
song-sort-instrument = Instrumento
song-instrument-harmonica = Armónica
song-instrument-guitar = Guitarra
song-instrument-reach = {$instrument} · {$percent}%
song-instrument-flute = Flauta
song-instrument-piano = Piano
editor-field-genre = Género
editor-field-genre-tooltip = El género musical de la canción.
no-songs-found = No se encontraron canciones. Añade carpetas en assets/songs/<artista>/<canción>/

# Opciones
options-title = Opciones
options-subtitle-audio = Audio
options-my-instruments = Mis instrumentos
options-my-instruments-tooltip = Lo que tocas. Una canción escrita para otra afinación u otro pie se coloca en el tuyo, y la página antes de cada canción ya abre en él.
options-guitar-tuning = Afinación de la guitarra
options-guitar-capo = Cejilla de la guitarra
options-flute-foot = Pie de la flauta
options-flute-view = Tabla de digitación de la flauta
options-follow-chart = Como está escrita cada canción
options-flute-view-fingering = Visible
options-flute-view-notes = Oculta
options-theme = Tema
options-language = Idioma
options-adaptive-difficulty = Dificultad Adaptativa
options-adaptive-difficulty-tooltip = Ajusta automáticamente cuántas notas de la canción se muestran a la vez, según tu desempeño.
options-fullscreen = Pantalla completa
options-fullscreen-tooltip = Juega en pantalla completa en vez de en una ventana.
options-colorblind-palette = Paleta para daltonismo
options-colorblind-palette-tooltip = Usa un par fijo de colores soplar/aspirar seguro para daltonismo, en vez de los colores de nota del tema actual.
options-reduced-motion = Menos movimiento
options-reduced-motion-tooltip = Detiene el movimiento decorativo de la pista — el salto al acertar, las colas animadas de las notas — mientras las notas siguen desplazándose con normalidad.
options-zoom = Zoom
options-music = Música
options-metronome = Metrónomo
options-zoom-tooltip = Ajusta el tamaño de toda la interfaz. Limitado por el tamaño de la ventana, para que la pantalla siga siendo usable.
options-zoom-label = {$percent}%
options-zoom-keep = ¿Mantener este nivel de zoom?
options-pitch-detect = Detección de tono
options-microphone = Micrófono
options-microphone-tooltip = De qué dispositivo de entrada capturar tu armónica.
options-mic-retry-tooltip = Intenta reconectar con el micrófono.
options-note-labels = Etiquetas de notas
options-note-labels-tooltip = Muestra las notas que caen como números de agujero, en vez de flechas de soplar/aspirar.
options-music-volume-tooltip = Volumen de la pista de acompañamiento.
options-metronome-volume-tooltip = Volumen del clic del metrónomo.
options-theme-tooltip = Cambia el tema visual de los menús.
options-content = Lecciones y canciones
options-content-tooltip = De dónde vienen las lecciones y canciones, y sus actualizaciones.
options-calibrate-input-lag = Calibrar la latencia de entrada
options-calibrate-input-lag-tooltip = Mide la latencia de audio de tu equipo y la aplica automáticamente.
options-back-tooltip = Vuelve al menú principal.
options-button-style = Botones de acción
options-button-style-tooltip = Cómo muestran icono y texto los botones de acción del Editor de Canciones.
options-button-style-icon-only = Solo icono
options-button-style-text-beside-icon = Texto junto al icono
options-button-style-text-only = Solo texto
theme-back-to-options = ← Volver a Opciones
theme-title = Tema

# Compartido
back = ← Volver

# Song Editor 2 — botones de transporte y panel de modificadores
editor-back-label = Volver
editor-mode-edit = Editar
editor-mode-record = Grabar
editor-mode-play = Reproducir
editor-mode-expected = Marcar notas correctas
editor-lock = Bloquear
editor-undo = Deshacer
editor-redo = Rehacer
editor-delete = Eliminar
editor-copy = Copiar
editor-paste = Pegar
editor-metronome = Metrónomo
editor-play = Reproducir
editor-pause = Pausar
editor-stop = Detener
editor-practice = Practicar
editor-finish = Finalizar
editor-save = Guardar
editor-load = Cargar
editor-browse = 📂 Examinar
editor-import-midi = ♬ Importar MIDI
mod-blow = Soplar
mod-draw = Aspirar
mod-bend = Doblar
mod-overblow = Oversoplo
mod-overdraw = Overaspiración
mod-slide = Slide
mod-fret-down = Traste −
mod-fret-up = Traste +
mod-string-up = Cuerda ↑
mod-string-down = Cuerda ↓
mod-harmonic = Armónico
mod-fingering = Digitación
mod-wah = Wah
mod-vibrato = Vibrato
mod-transpose-up = Transponer arriba
mod-transpose-down = Transponer abajo
mod-delete = Eliminar
editor-tool-select = Seleccionar
editor-tool-erase = Borrar Tramo
editor-tool-remove = Quitar Tramo
editor-tool-tempo = Tempo

# Song Editor 2 — etiquetas de los campos de metadatos
editor-field-tempo = Tempo de la Música
editor-field-pickup = Anacrusa (tiempos)
editor-field-time-signature = Compás
editor-field-time-signature-tooltip = Cuántos tiempos hay en un compás. El número inferior indica una duración de nota, por eso siempre es 1, 2, 4, 8 o 16.
editor-field-key = Tonalidad
editor-field-position = Posición
editor-field-harmonica = Armónica
editor-field-music = Música de Fondo
editor-field-name = Nombre
editor-field-author = Autor
editor-field-difficulty = Dificultad
editor-field-difficulty-tooltip = Haz clic para elegir fácil, intermedio, avanzado o experto.
editor-field-feel = Sensación de la canción
editor-field-feel-tooltip = Elige subdivisión recta o shuffle para el metrónomo; predeterminado conserva la elección del jugador.
editor-field-source = Fuente
editor-field-license = Licencia
editor-field-description = Descripción
editor-field-perfect-window = Ventana perfecta (ms)
editor-field-good-window = Ventana buena (ms)
editor-field-miss-window = Ventana de fallo (ms)
editor-field-combo-enabled = Combo
editor-field-combo-base = Base del combo
editor-field-combo-step = Incremento del combo
editor-field-combo-max = Máximo del combo
editor-field-combo-decay = Decaimiento del combo (ms)
editor-field-loop-type = Tipo de bucle
editor-field-loop-repeat = Repetir bucle
editor-field-loop-start = Frase inicial del bucle
editor-field-loop-end = Frase final del bucle
editor-field-midi-track = Pista MIDI
editor-field-midi-track-tooltip = Qué pista del archivo MIDI importado colocar en la cuadrícula.
editor-field-scale = Escala
editor-field-scale-tooltip = Contra qué escala se mide el tinte rojo de "fuera de la escala" en la cuadrícula.
editor-field-text-tooltip = Haz clic para editar; escribe un valor y luego haz clic fuera o pulsa Intro para confirmar.
editor-harmonica-diatonic = ‹ Diatónica (10 orificios) ›
editor-harmonica-paddy-richter = ‹ Paddy Richter (10 orificios) ›
editor-harmonica-country-tuned = ‹ Afinación country (10 orificios) ›
editor-harmonica-natural-minor = ‹ Menor natural (10 orificios) ›
editor-harmonica-chromatic = ‹ Cromática (12 orificios) ›
editor-harmonica-chromatic-16 = ‹ Cromática (16 orificios) ›
editor-instrument-guitar = Guitarra
editor-instrument-flute = Flauta
editor-field-content-kind = Grabación
editor-content-kind-song = ‹ Grabar Canción ›
editor-content-kind-lesson = ‹ Grabar Lección ›
editor-field-snap-mode = Ajuste de Cuadrícula
editor-snap-mode-sixteenth = ‹ Semicorcheas rectas ›
editor-snap-mode-shuffle = ‹ Shuffle (corcheas con swing) ›
editor-snap-mode-triplet = ‹ Tresillos de corchea ›

# Song Editor 2 — sílabas de conteo de la regla de tiempos. Se imprimen entre
# los números de tiempo, en los ticks donde el ajuste activo puede colocar una
# nota: "y" en la mitad del tiempo (semicorcheas rectas) o en la segunda parte
# del tresillo, "a" en la tercera. El shuffle usa "a", no "y" — es la tercera
# parte de un tresillo sin la segunda.
editor-beat-count-and = y
editor-beat-count-a = a
editor-phrase-marker-tooltip = Frase en el pulso {$tick}: {$details}
editor-phrase-editor-title = Frase en {$position}
editor-phrase-editor-close = Cerrar el editor de frase
editor-phrase-editor-section = Sección
editor-phrase-editor-chord = Acorde
editor-phrase-editor-groove = Groove
editor-phrase-editor-lyric = Letra
editor-field-twelve-bar-tint = Fondo de Blues de 12 Compases

# Song Editor 2 — leyenda de colores (tercera columna del formulario)
editor-legend-toggle = Leyenda
editor-legend-toggle-tooltip = Muestra u oculta la columna de leyenda de colores.
editor-flute-view = Ver digitación
editor-flute-view-tooltip = Mostrar las llaves de la flauta como filas, cada nota como la digitación que la toca, en vez de su altura
editor-legend-notes = Colores de las notas (cuadrícula)
editor-legend-normal = Nota normal de soplo/aspiración
editor-legend-bend = Bend (cuanto más profundo, más rojo)
editor-legend-overblow = Overblow
editor-legend-overdraw = Overdraw
editor-legend-slide = Slide (solo cromática)
editor-legend-out-of-scale = Tinte rojo = fuera de la escala de la canción
editor-legend-selected = Borde dorado = nota seleccionada
editor-legend-blow = Soplo
editor-legend-draw = Aspiración
editor-legend-dragging = Al arrastrar una nota
editor-legend-drag-ok = Posición de destino válida
editor-legend-drag-bad = Inválida (superposición o técnica incompatible)
editor-legend-elsewhere = En otras partes de la pantalla
editor-legend-tempo-marker = Marcador de cambio de tempo (encabezado de la cuadrícula)
editor-legend-repeat-marker = Signo de repetición o casilla
editor-legend-triplet-line = Línea de subdivisión de tresillo (pulsos 4/8 del tiempo)
editor-legend-split-point = Herramienta Seleccionar: punto de división
editor-legend-range-preview = Herramienta Seleccionar: vista previa del rango
editor-legend-active-button = Botón de modo/herramienta actualmente activo
editor-legend-scrollbar-blow = Minimapa de la barra de desplazamiento: nota de soplo
editor-legend-scrollbar-draw = Minimapa de la barra de desplazamiento: nota de aspiración
editor-legend-scrollbar-note = Nota: aquí ese azul/naranja significa soplo/aspiración — un significado distinto al de los colores de las notas anteriores, que representan la técnica.

# Song Editor 2 — campos exclusivos de lección (mostrados mientras
# "Grabar Lección" está activo)
editor-lesson-details-header = Detalles de la Lección
editor-field-lesson-id = ID de Lección
editor-field-lesson-unit = Unidad
editor-field-lesson-explanation = Explicación
editor-field-lesson-prerequisites = Requisitos Previos
editor-field-lesson-pass-criteria = Criterio de Aprobación
editor-field-lesson-threshold = Umbral
editor-field-lesson-technique = Técnica
editor-field-lesson-progression = Progresión
editor-field-lesson-scale = Escala de la lección
editor-field-lesson-path = Ruta del curso

# Song Editor 2 — títulos de diálogos de archivo
dialog-save-chart = Guardar partitura
dialog-load-chart = Cargar partitura
dialog-save-lesson = Guardar lección
dialog-load-lesson = Cargar lección
dialog-select-music = Seleccionar música de fondo
dialog-select-midi = Seleccionar archivo MIDI
dialog-file-name = Nombre de archivo:
dialog-save = Guardar
dialog-cancel-esc = Cancelar  (Esc)

# Song Editor 2 — mensajes de validación al arrastrar
drag-denied-bend = Este orificio no admite esta profundidad de doblado
drag-denied-overblow = El oversoplo solo está disponible en los orificios 1–6
drag-denied-overdraw = La overaspiración solo está disponible en los orificios 7–10
drag-denied-overlap = Ya hay otra nota aquí

# Song Editor 2 — confirmación de la herramienta Borrar/Quitar de la línea de tiempo
editor-confirm-erase = ¿Borrar del compás {$from} al {$to}? Se eliminará cada nota de ese tramo — el resto de la canción se queda exactamente donde está.
editor-confirm-remove = ¿Quitar del compás {$from} al {$to}? Se eliminará cada nota de ese tramo, y todo lo siguiente se desplazará hacia atrás para cerrar el hueco.

# Song Editor 2 — mensajes del modo de práctica
practice-no-music = No hay música de fondo configurada — ¡toca junto con la partitura!
practice-prompt = ▶ Toca {$note}…
practice-wrong-note = ▶ {$got} → se necesita {$expected}
practice-hit-perfect = ✓ PERFECTO  {$note}  +{$pts} pts
practice-hit-good = ✓ BIEN  {$note}  +{$pts} pts
practice-missed = ✗ Fallaste {$note}
practice-done = Hecho — {$hits}/{$total} notas  ·  {$score} pts
editor-record-status = ⏺ Grabando — {$count} notas capturadas
editor-count-in-status = ◔ Prepárate — grabación en {$seconds}s
editor-metronome-tooltip = Alterna el clic del metrónomo durante Grabar/Reproducir/Practicar
editor-save-success = ✓ Guardado: {$path}
editor-save-warning = ‼ Guardado con avisos: {$detail}
editor-save-failed = ✗ Error al guardar: {$detail}
editor-load-success = ✓ Cargado: {$path}
editor-load-failed = ✗ Error al cargar: {$detail}
editor-load-instrument-restricted = Esta edición solo abre archivos de {$instrument}.
editor-midi-import-success = ✓ Se importaron {$count} notas MIDI para armónica en {$key}
editor-midi-import-warning = ‼ Se importaron {$count} notas MIDI para armónica en {$key} — {$approximated} aproximadas, {$mixed} acordes con respiración mixta, {$duplicate} acordes con agujero duplicado
editor-midi-import-failed = ✗ Error al importar MIDI: {$detail}

# Song Editor 2 — descripciones de los botones
editor-back-tooltip = Salir del editor y volver al menú principal
editor-mode-edit-tooltip = Cambiar al modo Editar — coloca, mueve y edita notas en la cuadrícula
editor-mode-record-tooltip = Cambiar al modo Grabar — graba notas de tu armónica directo en la cuadrícula
editor-mode-play-tooltip = Cambiar al modo Reproducir — reproduce o practica la partitura
editor-mode-expected-tooltip = Solo en builds de desarrollo: marca las notas correctas encima de una grabación, para el benchmark de detección de notas (note_bench)
editor-lock-tooltip = Bloquear la cuadrícula para evitar ediciones accidentales al revisar
editor-undo-tooltip = Deshacer la última edición (colocar/mover/eliminar nota, pegar, Borrar/Quitar, una toma de grabación entera, ...)
editor-redo-tooltip = Rehacer la última edición deshecha
editor-delete-tooltip = Eliminar la(s) nota(s) seleccionada(s)
editor-copy-tooltip = Copiar la(s) nota(s) seleccionada(s)
editor-paste-tooltip = Pegar las últimas notas copiadas al inicio de la vista actual
editor-save-tooltip = Guardar esta partitura en un archivo .harpchart
editor-load-tooltip = Cargar una partitura desde un archivo .harpchart
editor-play-tooltip = Iniciar o reanudar la reproducción de la partitura
editor-pause-tooltip = Pausar la reproducción en el mismo punto
editor-stop-tooltip = Detener la reproducción y volver el cursor al inicio
editor-practice-tooltip = Modo práctica — toca con tu instrumento y recibe retroalimentación en vivo
editor-record-play-tooltip = Empieza a grabar desde la posición actual — o reanuda una grabación en pausa
editor-record-stop-tooltip = Termina la grabación — el cursor se queda donde paró
editor-finish-tooltip = Finaliza la grabación y vuelve al inicio — grabar de nuevo reemplaza las notas sobre las que toques
editor-record-detect-label = Detectar
editor-debug-recording-button = Grabación de Depuración
editor-debug-recording-tooltip = Solo en builds de desarrollo: también graba el audio bruto del micrófono en assets/debug_songs/<song>/ al guardar, para diagnosticar problemas de detección de tono más tarde
editor-debug-recording-erase = Borrar Grabación
editor-debug-recording-erase-tooltip = Descarta el audio bruto capturado para que la próxima grabación empiece de cero
editor-debug-recording-off = Apagado
editor-debug-recording-armed = Listo — pulsa Play para grabar
editor-debug-recording-status = Grabando — {$secs}s capturados
mod-blow-tooltip = Establecer la nota seleccionada como soplo (exhalar)
mod-draw-tooltip = Establecer la nota seleccionada como aspiración (inhalar)
mod-bend-tooltip = Alternar la profundidad de doblado de la nota seleccionada: ninguno → medio tono → tono completo → tono y medio
mod-overblow-tooltip = Establecer la nota seleccionada como oversoplo (técnica avanzada de soplo, solo diatónica)
mod-overdraw-tooltip = Establecer la nota seleccionada como overaspiración (técnica avanzada de aspiración, solo diatónica)
mod-slide-tooltip = Establecer la nota seleccionada para usar el botón slide (solo armónicas cromáticas)
mod-fret-down-tooltip = Mover la nota de guitarra seleccionada un traste abajo, o bajar el traste de la próxima nota
mod-fret-up-tooltip = Mover la nota de guitarra seleccionada un traste arriba, o subir el traste de la próxima nota
mod-string-up-tooltip = Mover la nota de guitarra seleccionada a la cuerda de arriba, manteniendo su altura
mod-string-down-tooltip = Mover la nota de guitarra seleccionada a la cuerda de abajo, manteniendo su altura
mod-harmonic-tooltip = Tocar la nota de guitarra seleccionada como armónico natural
mod-fingering-tooltip = Tocar la nota de flauta seleccionada con su siguiente digitación
mod-wah-tooltip = Alternar la velocidad de wah-wah de la nota seleccionada
mod-vibrato-tooltip = Alternar la velocidad de vibrato de la nota seleccionada
mod-depth = Profund.
mod-depth-tooltip = Profundidad del vibrato/wah de la nota seleccionada, o de la próxima nota que coloques. Clic para avanzar ¼ → ½ → ¾ → 1.
mod-call = Llamada
mod-call-tooltip = Marca la frase de la nota seleccionada como llamada: el juego la toca primero y espera tu respuesta.
mod-split = Split
mod-split-tooltip = Marca la frase de la nota seleccionada como split con bloqueo de lengua.
mod-phrase = Frase
mod-phrase-tooltip = Abre las etiquetas de sección / acorde / groove de la frase de la nota seleccionada.
mod-transpose-up-tooltip = Transpone la selección (o todo) un semitono arriba — Ctrl+↑, Ctrl+Shift+↑ para una octava
mod-transpose-down-tooltip = Transpone la selección (o todo) un semitono abajo — Ctrl+↓, Ctrl+Shift+↓ para una octava
editor-transposed = ✓ {$count} notas transpuestas {$semitones} semitonos
editor-transposed-warning = ‼ {$count} notas transpuestas {$semitones} semitonos — {$kept} sin cambios (imposibles o sitio ocupado), {$mixed} acordes con respiración mixta, {$duplicate} acordes con agujero duplicado
editor-technique-skipped = ‼ {$count} de las notas seleccionadas no admiten esa técnica y se quedaron como estaban
mod-delete-tooltip = Eliminar la nota seleccionada
editor-tool-select-tooltip = Haz clic en un punto de la línea de tiempo y luego en un lado (o haz clic y arrastra para seleccionar un rango)
editor-tool-erase-tooltip = Haz clic en un punto de la línea de tiempo y luego en un lado (o haz clic y arrastra un tramo) para borrar sus notas, dejando un hueco
editor-tool-remove-tooltip = Haz clic en un punto de la línea de tiempo y luego en un lado (o haz clic y arrastra un tramo) para borrar sus notas y desplazar todo lo siguiente hacia atrás, cerrando el hueco
editor-tool-tempo-tooltip = Haz clic en la regla para añadir un cambio de tempo ahí, o haz clic en uno existente para quitarlo
editor-tool-meter = Compás
editor-tool-meter-tooltip = Haz clic en la regla para añadir un cambio de compás en ese tiempo; haz clic en un cambio para pasar al siguiente compás, dando la vuelta completa para quitarlo.
editor-tool-repeat = Repetir
editor-tool-repeat-tooltip = Repite los compases seleccionados en la regla. Pulsa de nuevo sobre los mismos compases para tocarlos una vez más, hasta cuatro veces, y otra más para quitar la repetición.
editor-tool-ending = Casilla
editor-tool-ending-tooltip = Convierte los compases seleccionados en una casilla: dentro de un pasaje repetido se tocan todas las veces menos la última; empezando justo después, solo la última. Pulsa de nuevo para quitarla.
editor-repeat-needs-selection = Primero selecciona compases en la regla (herramienta Seleccionar).
editor-ending-needs-repeat = Una casilla va dentro de un pasaje repetido, o empieza justo donde este termina.
editor-harmonica-toggle-tooltip = Haz clic para alternar entre afinaciones diatónicas y diseños cromáticos de 12 o 16 orificios
editor-content-kind-toggle-tooltip = Haz clic para alternar entre grabar una canción normal y una lección del currículo
editor-snap-mode-toggle-tooltip = Haz clic para alternar la subdivisión del pulso a la que se ajusta un clic en la cuadrícula — semicorcheas rectas, corcheas shuffle (con swing) o tresillos de corchea rectos
editor-lesson-form-tooltip = Campos del currículo para lesson.json — solo se usan mientras "Grabar Lección" está activo
editor-lesson-details-toggle-tooltip = Haz clic para mostrar u ocultar los campos del currículo de la lección
editor-field-lesson-pass-criteria-tooltip = Haz clic para alternar cómo se evalúa esta lección — Ninguno, Precisión, Técnica, Adherencia a la Escala, Adherencia a Notas del Acorde, Disciplina de Frase
editor-field-lesson-technique-tooltip = Haz clic para alternar qué técnica se evalúa — solo se usa cuando el Criterio de Aprobación es Técnica
editor-field-lesson-progression-tooltip = Haz clic para alternar la progresión de acompañamiento de una lección basada en jam — Ninguna, Estándar, Quick-Change, Menor
editor-field-lesson-scale-tooltip = Haz clic para alternar la escala usada para evaluar una lección de jam
editor-field-lesson-path-tooltip = Haz clic para elegir si esta lección es obligatoria o una rama optativa
editor-field-key-tooltip = Recorre las tonalidades musicales
editor-field-position-tooltip = Haz clic para recorrer las posiciones de interpretación
editor-browse-tooltip = Elegir un archivo de audio de música de fondo para esta partitura
editor-import-midi-tooltip = Cargar un archivo MIDI y elegir una pista para colocarla en la cuadrícula de notas — Guardar escribe entonces una pista de acompañamiento a partir de sus otras pistas
editor-silence-track-label = Silencio
editor-silence-track-tooltip = El intervalo, en segundos, entre cada par de notas consecutivas

# Lecciones — menú, lector, veredicto en resultados
menu-lessons = Lecciones
no-lessons-found = No se encontraron lecciones. Añade carpetas en assets/lessons/<unidad>/<lección>/
lesson-passed = Superada
lesson-start = Empezar la Lección
lesson-widget-metronome-toggle = Iniciar / Detener
lesson-widget-tempo-decrease = − 5 BPM
lesson-widget-tempo-increase = + 5 BPM
lesson-widget-feel-toggle = Recto / Shuffle / Tresillos
lesson-widget-sound-toggle = Sonido activado / desactivado
lesson-widget-key-previous = Tono anterior
lesson-widget-key-next = Tono siguiente
lesson-widget-bar-previous = Compás anterior
lesson-widget-bar-next = Compás siguiente
lesson-widget-bar-reset = Volver al compás 1
lesson-widget-section-previous = Sección anterior
lesson-widget-section-next = Sección siguiente
lesson-widget-section-reset = Volver a la sección 1
lesson-widget-step-previous = Paso anterior
lesson-widget-step-next = Paso siguiente
lesson-widget-step-reset = Volver al paso 1
lesson-mark-done = Marcar como Hecha
lesson-goal-accuracy = Objetivo: {$pct}% de precisión general
lesson-goal-technique = Objetivo: {$pct}% de precisión en las notas de {$technique}
lesson-goal-finish = Objetivo: tocarla hasta el final
lesson-goal-scale-adherence = Objetivo: {$pct}% de las notas dentro de la escala o mejor
lesson-goal-chord-tone-adherence = Objetivo: {$pct}% de las notas como notas del acorde
lesson-goal-phrase-discipline = Objetivo: {$pct}% de las notas tocadas fuera de una pausa — deja espacio
lesson-complete-banner = LECCIÓN SUPERADA
lesson-failed-banner = Objetivo no alcanzado — relee la lección e inténtalo de nuevo

# Juego — cuenta atrás, leyenda, pistas del diagrama de armónica
gameplay-get-ready = PREPÁRATE
gameplay-legend-blow = ■ SOPLO
gameplay-legend-draw = ■ ASPIRACIÓN
harmonica-overlay-hint-view = Armónica  ·  se ilumina mientras tocas
harmonica-overlay-hint-select = Armónica  ·  haz clic en una nota, o enfoca el diagrama y usa las flechas
gameplay-chart-info = Tono: {$key}  ♩ = {$bpm}  {$time_sig}
gameplay-chart-author = Canción: {$author}
gameplay-techniques-toggle = {$arrow} TÉCNICAS

# Gameplay — the judgment label at the hit line, one per scoring outcome
gameplay-judgment-perfect = ¡PERFECTO!
gameplay-judgment-good = BIEN
gameplay-judgment-early = ADELANTADO
gameplay-judgment-late = RETRASADO
gameplay-judgment-no-attack = FALLO
gameplay-judgment-wrong-pitch = NOTA INCORRECTA
gameplay-judgment-wrong-pitch-detail = esperado {$expected}  ·  oído {$heard}
gameplay-judgment-wrong-pitch-detail-unplaceable = esperado {$expected}
gameplay-judgment-incomplete-chord = ACORDE INCOMPLETO
gameplay-judgment-technique = TÉCNICA

# Menú de pausa
# Gameplay — live badges for whichever practice aids are on
gameplay-badge-speed = {$pct}% de velocidad · sin música
gameplay-badge-wait = esperando cada nota
gameplay-badge-loop = bucle {$start}s–{$end}s

# Gameplay — the wait-for-note coaching card at the hit line
gameplay-wait-play = Toca {$tab}
gameplay-wait-hearing = oyendo {$tab}
gameplay-wait-listening = escuchando…

pause-group-playback-aids = AYUDAS DE REPRODUCCIÓN
pause-group-phrase-practice = PRÁCTICA DE FRASE
pause-quit-song = Salir de la canción
pause-paused = EN PAUSA
pause-resume = Continuar
pause-restart = Reiniciar
pause-learned-label = Cobertura objetivo:
pause-finish-lesson = Terminar lección
pause-wait-for-note-button = ⏸ Esperar nota
pause-wait-for-note-on = Esperar nota: activado
pause-wait-for-note-off = Esperar nota: desactivado
pause-flute-view-button = Tabla de digitación
pause-flute-view-fingering = Tabla de digitación: visible
pause-flute-view-notes = Tabla de digitación: oculta
pause-speed = Velocidad: {$pct}%
pause-adaptive-difficulty-button = Cobertura de frase
pause-adaptive-difficulty-on = Activada
pause-adaptive-difficulty-off = Desactivada · todas las notas
pause-phrase-section = Sección: { $name } · Cobertura: { $pct }%
pause-phrase-no-sections = No hay frases en esta canción
pause-drag-section-hint = Selecciona una sección del mapa o de la partitura.
pause-notes-update-hint = La cobertura revela el comienzo de la frase y conserva los acordes completos.
pause-drag-loop-hint = Selecciona una sección y activa Repetir sección.

# Overlay del metrónomo
metronome-click-off = clic: apagado
metronome-click-on = clic: encendido
metronome-feel-straight = ritmo: recto
metronome-feel-shuffle = ritmo: shuffle

# Entrenador de Bends
bending-drill-off = Ejercicio: apagado
bending-drill-on = Ejercicio: encendido · racha {$streak}
bending-hint = Esc para volver  ·  M silencia el clic  ·  feel alterna recto/shuffle
bending-drill-explanation = Elige objetivos del alcance actual, con preferencia por los que no has probado, controlas con menos seguridad o no practicas hace tiempo. Completa la forma de práctica para avanzar; Saltar, o dejar la armónica en silencio, avanza sin contar en tu contra.
bending-no-note-for-technique = Este agujero no tiene nota para esa técnica.
bending-key-label = Tono
bending-listen-button = 🔊 Escuchar
bending-listen-natural-button = 🔊 Natural
bending-listen-target-button = 🔊 Objetivo
bending-drill-button = 🎲 Ejercicio
bending-adv-toggle = Avanzado
bending-adv-reset = Restablecer
bending-adv-tolerance = Tolerancia
bending-adv-hold = Sostener para aprobar
bending-adv-timeout = Tiempo de intento
bending-adv-a4 = Referencia A4
bending-adv-trace = Duración del trazo
bending-adv-smoothing = Suavizado del trazo
bending-adv-subdivision = Pulso por tiempo
bending-adv-stability-heading = Este intento
bending-adv-mean = Media: {$value}
bending-adv-spread = Dispersión: {$value}
bending-adv-best-hold = Mejor sostenido: {$value}
bending-adv-vibrato = Vibrato: {$value}
bending-adv-center = Lengüeta medida: {$value}
bending-adv-clear-center = Olvidar lengüeta medida
bending-setup-button = Configuración
bending-setup-summary = Armónica en {$key} · {$algo}
bending-skip-button = Saltar
bending-progress-none = Aún sin practicar
bending-progress = {$hits} de {$attempts} controlados
bending-scope-button = Alcance
bending-scope-status = Alcance: {$scope}
bending-scope-first = Primeros bends
bending-scope-all = Todos los bends
bending-scope-blow = Bends soplados
bending-scope-over = Overbends
bending-scope-custom-selected = Personalizado (celda seleccionada)
bending-scope-custom-count = Personalizado ({$count} celdas)
bending-shape-button = Práctica
bending-shape-free = Exploración libre
bending-shape-find-hold = Encontrar y sostener
bending-shape-bend-release = Bend y regreso
bending-shape-repeated = Bends repetidos
bending-shape-ladder = Escalera de bends
bending-shape-overbend-response = Respuesta de overbend
bending-shape-status = {$shape} · {$phase}
bending-phase-waiting = esperando
bending-phase-travel = ve al objetivo
bending-phase-holding = sostén
bending-phase-returning = vuelve a natural
bending-phase-complete = completo
bending-play-it-target = Tócala — objetivo {$note}
bending-wrong-pitch = Oigo {$note} — toca el agujero {$hole} seleccionado
bending-signal-unstable = Señal inestable — mantén la nota firme
bending-rail-natural = Natural
bending-rail-target = Objetivo
bending-rail-natural-note = Natural {$note}
bending-rail-target-note = Objetivo {$note}
bending-metric-distance = Distancia {$value}
bending-metric-stability = Estabilidad {$value}
bending-metric-hold = Sostén {$value}
bending-check-natural-button = Comprobar nota natural
bending-check-natural-idle = Opcional: comprueba la nota natural {$note} antes del bend
bending-check-natural-listening = Mantén estable la nota natural {$note}…
bending-check-natural-ready = ✓ La nota natural {$note} se detecta claramente
bending-in-tune = ✓ Afinado  ({$note})
bending-cents-sharp = ↑ {$cents} cents agudo  (objetivo {$note})
bending-cents-flat = ↓ {$cents} cents grave  (objetivo {$note})
bending-detect-label = Detectar
bending-tempo-decrease = Reducir tempo
bending-tempo-increase = Aumentar tempo
bending-target-label = Objetivo: Agujero {$hole} · {$technique}
bending-technique-blow = Soplo
bending-technique-draw = Aspiración
bending-technique-bend-half = Bend de ½ tono
bending-technique-bend-whole = Bend de 1 tono
bending-technique-bend-three-half = Bend de 1½ tonos
bending-technique-overblow = Overblow
bending-technique-overdraw = Overdraw
bending-technique-hint-blow = Sopla de forma estable por el agujero con una presión suave y relajada.
bending-technique-hint-draw = Aspira de forma estable por el agujero con una presión suave y relajada.
bending-technique-hint-draw-bend-half = Aspira suavemente y mueve la parte posterior de la lengua para bajar medio tono. Moldea el aire; no aspires con más fuerza.
bending-technique-hint-draw-bend-whole = Aspira suavemente y mueve más la parte posterior de la lengua para bajar un tono. Moldea el aire; no aspires con más fuerza.
bending-technique-hint-draw-bend-three-half = Aspira suavemente y profundiza la posición de la lengua para bajar un tono y medio. Moldea el aire; no aspires con más fuerza.
bending-technique-hint-blow-bend-half = Sopla suavemente y ajusta la parte posterior de la lengua para bajar medio tono. Moldea el aire; no soples con más fuerza.
bending-technique-hint-blow-bend-whole = Sopla suavemente y mueve más la lengua para bajar un tono. Moldea el aire; no soples con más fuerza.
bending-technique-hint-blow-bend-three-half = Sopla suavemente y profundiza la posición de la lengua para bajar un tono y medio. Moldea el aire; no soples con más fuerza.
bending-technique-hint-overblow = Empieza soplando suavemente y estrecha la cavidad oral hasta que la lengüeta de soplo se cierre y suene la de aspiración. Tanto el bloqueo de lengua como el fruncido pueden funcionar; evita la fuerza.
bending-technique-hint-overdraw = Empieza aspirando suavemente y estrecha la cavidad oral hasta que la lengüeta de aspiración se cierre y suene la de soplo. Tanto el bloqueo de lengua como el fruncido pueden funcionar; evita la fuerza.
bending-technique-hint-over-unsupported = El agujero {$hole} no admite overblow ni overdraw en esta disposición.

# Jam Session
jam-loop-button = ↻ Bucle
jam-loop-off = Bucle: apagado
jam-loop-on = Bucle: encendido
jam-end-after-chorus-button = Terminar después de este chorus
jam-keep-playing = Seguir tocando
jam-ending-after-chorus = Terminando después de este chorus…
jam-ended = Terminado — reinicia o sal
jam-form-position = Chorus {$chorus} · Compás {$bar}
jam-hole-map-hint = Tu armónica  ·  dorado = tono del acorde ahora mismo  ·  verde = nota de la escala de blues  ·  soplo arriba / aspiración abajo
jam-call-response-button = ⇄ Pregunta y Respuesta
jam-call-response-off = Pregunta y Respuesta: apagado
jam-call-response-on = Pregunta y Respuesta: encendido
jam-call-response-listen = Escucha…
jam-call-response-your-turn = Tu turno
jam-call-density-button = Fraseo
jam-call-density-sparse = Fraseo: espaciado
jam-call-density-conversational = Fraseo: conversado
jam-call-density-busy = Fraseo: denso
jam-adaptive-band-button = Banda adaptativa
jam-adaptive-band-on = Banda adaptativa: activada
jam-adaptive-band-off = Banda adaptativa: desactivada
jam-detected-blow = Agujero {$hole} soplo
jam-detected-draw = Agujero {$hole} aspiración
jam-detected-pitch = Nota {$note}
jam-detected-none = —
jam-midi-track-mute-tooltip = Haz clic para silenciar/activar esta pista
jam-rhythm-guide = Guía de Ritmo
jam-guides-button = Guías
jam-guides-off = Guías: ocultas
jam-guides-on = Guías: visibles
jam-position-label = Posición: {$position}
jam-spectrogram-style-button = ↻ Vista
jam-spectrogram-style-bars = Barras
jam-spectrogram-style-oscilloscope = Osciloscopio

# Pantalla de resultados
results-song-complete = CANCIÓN COMPLETADA
results-by-technique = Por técnica
results-new-best = ◆ ¡NUEVO RÉCORD! ◆
results-biggest-combo = Combo más alto
results-perfect-hits = Aciertos perfectos
results-good-hits = Buenos aciertos
results-delayed-hits = Aciertos tardíos
results-misses = Fallos
results-technique-normal = Notas normales
results-technique-bend = Bends
results-technique-vibrato = Vibrato
results-technique-wah = Wah
results-technique-overblow = Overblow
results-technique-overdraw = Overdraw
results-technique-slide = Slide
results-technique-clean-attack = Ataque limpio
results-increase-latency = Aumentar el retraso de entrada a {$ms}ms
results-decrease-latency = Reducir el retraso de entrada a {$ms}ms
results-score = Puntuación: {$points}
results-best-score = Mejor puntuación
results-accuracy-caption = de precisión
results-observation-technique = {$technique}: {$hits} de {$total} acertaron — ahí están los próximos puntos
results-observation-missed = {$misses} de {$total} notas ni sonaron — baja el ritmo con la Velocidad de práctica o Esperar la nota
results-observation-late = El {$pct}% de tus aciertos llegaron tarde — anticipa la línea de acierto, o aplica el ajuste de tiempo de abajo
results-observation-early = El {$pct}% de tus aciertos llegaron pronto — deja que la nota llegue a la línea, o aplica el ajuste de tiempo de abajo
results-observation-leaky = Solo {$clean} de {$total} ataques fueron limpios — se cuela un agujero vecino; cierra más la embocadura
results-observation-solid = Nada destaca — puedes pasar a una canción más difícil
results-timing = Tiempo (media {$ms}ms)
results-timing-early = pronto {$n}
results-timing-on-time = a tiempo {$n}
results-timing-late = tarde {$n}
results-lesson-reached = Esta vez: {$pct}%
results-retry = Reintentar
results-practice-missed = Practicar el tramo fallado
results-continue = Continuar

# Calibración de latencia
calibration-title = Calibración de Latencia
calibration-mic-label = Mic
calibration-instructions = Toca cualquier nota en cada pulso — el juego mide cuánto tarda el micrófono en detectar el sonido.
calibration-mean-offset-placeholder = Desfase medio: —
calibration-mean-offset = Desfase medio: {$sign}{$ms}ms
calibration-suggested-placeholder = Actual: —   →   Sugerido: —
calibration-suggested = Actual: {$current}ms   →   Sugerido: {$suggested}ms
calibration-get-ready = Prepárate…
calibration-hits-recorded = {$hits} / {$total} golpes registrados
calibration-complete = ¡Calibración completada!
calibration-start = Empezar
calibration-apply = Aplicar
calibration-try-again = Intentar de nuevo
calibration-cancel = ← Cancelar

# Opciones
options-input-lag = Retardo de entrada
options-input-lag-tooltip = Adelanta/retrasa las notas detectadas para ajustarse al retardo de audio de tu equipo.

# Recorrido guiado del tutorial (menu::tutorial)
tutorial-step = Paso {$n} de {$total}
tutorial-skip = Saltar Tutorial
tutorial-title-main = Menú Principal
tutorial-body-main = Tu base — cambia de instrumento, ve a Jugar, abre Opciones o encuentra Ayuda desde aquí.
tutorial-body-main-fixed-instrument = En Jugar encontrarás canciones y lecciones, en Opciones podrás configurar el micrófono y en Ayuda encontrarás orientación.
tutorial-title-play = Jugar
tutorial-body-play = Elige una canción real, crea una, empieza una jam, practica notas o sigue las lecciones — elige cómo quieres jugar.
tutorial-title-mode-select = Selector de canciones
tutorial-body-mode-select = Explora todas las canciones, ordénalas por banda, dificultad, nombre o género y busca en el catálogo.
tutorial-title-gameplay = Tocando una Canción
tutorial-body-gameplay = Las notas caen hacia la línea de acierto — toca la nota correcta en tu armónica en el momento justo para anotar.
tutorial-title-jam-session-menu = Jam Session
tutorial-body-jam-session-menu = Elige una canción real para improvisar, o genera una base instantánea.
tutorial-title-jam-session = Jam Session
tutorial-body-jam-session = Juego libre: la rejilla de 12 compases y un mapa de agujeros en vivo guían tu improvisación — nada aquí se puntúa.
tutorial-title-bending-trainer = Entrenador de Bends
tutorial-body-bending-trainer = Practica bends de forma aislada: elige un objetivo en el diagrama, escúchalo y luego intenta igualarlo.
tutorial-title-options = Opciones
tutorial-body-options = El volumen, el estilo de las notas y la calibración del micrófono están aquí.
tutorial-title-theme = Tema
tutorial-body-theme = Elige un tema visual para los menús — cambia los fondos y el estilo de los botones.
tutorial-title-lessons = Lecciones
tutorial-body-lessons = Sigue las rutas de aprendizaje de tu instrumento, con explicaciones y ejercicios cortos.
tutorial-title-jam-generate = Generar Jam
tutorial-body-jam-generate = Genera una base instantánea en cualquier tono y tempo — sin necesidad de una canción.
tutorial-title-song-editor = Editor de Canciones
tutorial-body-song-editor = Crea o edita una partitura en esta cuadrícula, luego reprodúcela o practica junto a ella en vivo.
tutorial-title-help-about = Ayuda
tutorial-body-help-about = Abre la documentación, repite este recorrido o consulta los créditos.

editor-tab-chart = Partitura
editor-tab-details = Detalles
# Saludo de primer arranque (menu::pages::welcome) — se muestra una sola
# vez, cuando aún no existe profile.json.
welcome-title = Bienvenido a Harmonicon
welcome-body = Tocas una armónica real en tu micrófono, y Harmonicon escucha y te puntúa mientras las notas avanzan. Nada funciona hasta que pueda oírte, así que empieza por ahí. Una armónica diatónica en Do sirve para casi todo lo de aquí.
welcome-setup-mic = Configurar el micrófono
welcome-tour = Hacer el tour guiado
welcome-lessons = Empezar con una lección
help-first-run = Primeros pasos
welcome-skip = Omitir por ahora
# Problemas de micrófono. `mic-warning-*` es el aviso durante el juego
# (gameplay::mic_warning_overlay), breve y sin el error bruto del
# dispositivo; `options-mic-*` es el aviso de Opciones, donde los detalles
# son justo lo que se busca.
mic-warning-failed = Sin micrófono — nada de lo que toques se puntuará. Revisa las Opciones.
mic-warning-permission = Esperando permiso del micrófono.
options-mic-failed = Sin micrófono: {$reason}
options-mic-awaiting-permission = Esperando permiso del micrófono — concédelo y reinténtalo
# Se muestra en el selector junto a un detector que solo resuelve una nota a
# la vez, porque elegirlo hace imposible acertar cualquier acorde.
algo-single-notes-only = solo notas sueltas
# Aviso durante el juego para esa combinación (gameplay::warning_banner).
chord-warning-monophonic = Esta canción tiene acordes, y el detector de tono elegido oye una nota a la vez. Elige JIT-MPE en Opciones para puntuarlos.
# "¿Qué armónica tienes?" (menu::pages::harp_check) — entre elegir la
# canción y cargarla.
harp-check-title = Tu armónica
harp-check-intro = Si la tuya es otra, dilo aquí y elige qué debe conservar el cambio.
harp-check-key = Tono
harp-check-type = Tipo
harp-check-mapping = Cuando la armónica sea distinta
harp-check-same-holes = Mismos agujeros (la melodía cambia de tono)
harp-check-transpose = Misma melodía (cambian los agujeros)
harp-check-play = Tocar
harp-check-load-failed = No se pudo abrir esta canción para este instrumento. Vuelve y elige otra canción.
harp-check-cost-clean = Se toca tal como está escrito en esta armónica.
harp-check-cost-bends = {$count} nota(s) necesitan un bend
harp-check-cost-overblows = {$count} nota(s) necesitan un overblow
harp-check-cost-unreachable = {$count} nota(s) no se pueden tocar en esta armónica
# Nombra la armónica para la que se escribió la canción, en la página de
# elección.
harp-check-chart-harp = Escrita para una armónica {$kind} en {$key}.
harp-kind-diatonic = diatónica
harp-kind-chromatic = cromática
harp-summary-diatonic = Diatónica
harp-summary-chromatic = Cromática
harp-summary-holes = {$n} agujeros
harp-summary-position = {$pos} posición
harp-banner-use = Usa una armónica en {$key}
harp-banner-key = tono de {$key}
harp-banner-fallback = Tocando en {$key}
harp-row-blow = soplo
harp-row-draw = aspiración
harp-row-overblow = overblow
harp-row-overdraw = overdraw
harp-row-slide = slide
# El selector de pista en la página de comprobación de la armónica, visible
# solo para un archivo importado con más de una parte tocable.
harp-check-track = Parte a tocar
harp-check-track-option = {$name} ({$instrument}) — {$notes} notas, {$percent}% tocable
harp-check-track-unnamed = Pista {$index}
# Encabezado sobre los cinco niveles de entrenamiento de una lección, con
# cuánto de la escalera se ha completado (el medidor de dominio).
lesson-training-heading = Entrenamiento — {$percent}% dominado
# Los cinco niveles de entrenamiento: el nombre de cada uno y lo que pide al jugador.
lesson-training-tier-isolate = Aislar
lesson-training-tier-isolate-about = La técnica sola, despacio, en un solo agujero.
lesson-training-tier-consolidate = Consolidar
lesson-training-tier-consolidate-about = El mismo ejercicio, un poco más rápido.
lesson-training-tier-vary = Variar
lesson-training-tier-vary-about = Todos los agujeros de la lección, en todas las profundidades que alcanzan.
lesson-training-tier-in-context = En Contexto
lesson-training-tier-in-context-about = La técnica dentro de una frase musical, en corcheas.
lesson-training-tier-interleave = Intercalar
lesson-training-tier-interleave-about = Un orden impredecible, para que no se pueda tocar de memoria.
# La meta de un nivel de entrenamiento: la línea de meta de la lección, luego el tempo y la duración del nivel.
lesson-training-goal = {$goal}, a {$bpm} BPM durante {$bars} compases
lesson-training-start = Empezar Entrenamiento

# The skill-tree view of the curriculum: one row per track.
lesson-tree-title = Árbol de Habilidades
lesson-tree-find-next = Buscar la siguiente lección
lesson-tree-broken = Este plan de estudios no se puede dibujar: {$error}
lesson-tree-unit-progress = {$done}/{$needed}
# El medidor de dominio de una pista sobre el árbol: cuánto de las escaleras de entrenamiento se ha completado.
lesson-tree-track-mastery = {$track} — {$percent}%
# La cola de repaso de calentamiento sobre el árbol: la etiqueta y un entrenamiento pendiente como "lección · nivel".
lesson-tree-warmup = Calentamiento:
lesson-tree-review-due = ↻ Repaso pendiente: vuelve a tocar su nivel más alto para mantener la habilidad
lesson-tree-warmup-item = {$lesson} · {$tier}
# La racha de práctica sobre el árbol, mostrada a partir de dos días.
lesson-tree-streak = {$days} días seguidos de práctica
lesson-tree-needs = Necesita: {$lessons}
lesson-tree-optional = Optativa

# Scored play — technique cue beside a note head, and the technique coach row
cue-target = → {$note}
cue-vibrato = vib {$rate}/s
cue-wah = wah {$rate}/s
coach-follow-pulse = Sigue
coach-bend-more = Dobla más
coach-on-target = Mantén
coach-too-far = Te pasaste
coach-swing-more = Más amplio
coach-faster = Más rápido
coach-slower = Más lento
coach-on-rate = Bien
coach-rate = {$rate}/s

song-clear-search = Borrar
song-results = {$count} canciones
song-none-selected = Selecciona una canción
song-no-results = No hay canciones coincidentes. Prueba menos palabras o borra la búsqueda.
song-picker-keys = Arriba/Abajo: Seleccionar   Enter: Seleccionar   /: Buscar   Esc: Volver
song-result-one = 1 canción

song-update = Actualizar canciones: {$name}

song-delete = Eliminar canción
song-confirm-delete = ¿Ocultar {$name} de esta fuente? Seguirá oculta tras las actualizaciones. Sus archivos se conservan.
song-retained = Conservada localmente — ya no está en {$repository}
song-delete-failed = No se pudo ocultar la canción: {$error}

dialog-overwrite = ¿Reemplazar el archivo existente {$path}?
sync-continue = Continuar sin los paquetes que faltan
dialog-yes = Sí
dialog-no = No
dialog-auto-decline = Revirtiendo en {$seconds} s…

# Personal song ratings and latest gameplay accuracy.
song-sort-rating = Mi valoración
song-sort-mastery = Dominio
song-mastery-filter = Filtrar dominio
song-mastery-all = Todas
song-mastery-unplayed = Sin jugar
song-mastery-low = Menos de 50%
song-mastery-medium = 50–79%
song-mastery-high = 80–100%
song-sort-times-played = Veces jugadas

harp-check-instrument-harmonica = Armónica
harp-check-instrument-guitar = Guitarra
instrument-check-title-guitar = Tu guitarra
instrument-check-title-flute = Tu flauta
instrument-check-title-piano = Tu piano
instrument-check-intro-guitar = Si tu guitarra está en otra afinación o lleva cejilla, dilo aquí: las notas siguen siendo las mismas y pasan a los trastes donde tu guitarra las toca.
instrument-check-intro-flute = Di qué pie tiene tu flauta. La nota más grave del pie en Do es C4; el pie en Si llega a B3.
instrument-check-intro-piano = Una parte de piano suena en las teclas que indica. Las teclas que le faltan a un teclado más pequeño se muestran, pero no cuentan.
instrument-check-tuning = Afinación
instrument-check-foot = Pie
instrument-check-chart-guitar = Escrita para guitarra en {$tuning}.
instrument-check-chart-flute = Escrita para flauta con {$foot}.
instrument-check-chart-piano = Escrita para un piano de {$keys} teclas.
instrument-check-cost-clean = Suena como está escrita en tu instrumento.
instrument-check-cost-frets = {$count} nota(s) cambian de traste en tu guitarra
instrument-check-cost-fingerings = {$count} nota(s) usan otra digitación en tu flauta
instrument-check-cost-unreachable = {$count} nota(s) quedan fuera del alcance de tu instrumento y no cuentan
guitar-tuning-charted = Como está escrita
instrument-check-capo = Cejilla
instrument-check-chart-guitar-capo = Escrita para guitarra en {$tuning}, cejilla en el traste {$fret}.
guitar-capo-none = Sin cejilla
guitar-capo-fret = Traste {$fret}
guitar-tuning-standard = Estándar (E A D G B E)
guitar-tuning-drop-d = Drop D (D A D G B E)
guitar-tuning-half-step-down = Medio tono abajo (Eb Ab Db Gb Bb Eb)
guitar-tuning-dadgad = DADGAD
guitar-tuning-open-g = Sol abierto (D G D G B D)
guitar-tuning-open-d = Re abierto (D A D F# A D)
flute-foot-c = Pie en Do (hasta C4)
flute-foot-b = Pie en Si (hasta B3)
harp-check-instrument-flute = Flauta
harp-check-instrument-piano = Piano

gameplay-guitar-window = Posición de la mano empieza en el traste {$fret} · Siguiente: {$next} · 0 = cuerda al aire
gameplay-guitar-window-capo = Posición de la mano empieza en el traste {$fret} · Siguiente: {$next} · 0 = la cejilla, en el traste {$capo}
gameplay-flute-next = Siguiente

editor-guitar-invalid = Edición imposible: comprueba los trastes, cuerdas ocupadas y alcance de la mano.
editor-flute-invalid = La flauta toca una nota a la vez: una nota no puede empezar junto a otra ni salir de la extensión de la flauta.
editor-guitar-select = Usar guitarra
editor-flute-select = Usar flauta
editor-instrument-piano = Piano
editor-piano-select = Usar piano
editor-piano-invalid = Una tecla no suena dos veces a la vez, y solo se pueden tocar las teclas del propio teclado.
editor-guitar-select-empty = Elige un documento vacío para cambiar de instrumento. Guarda la partitura actual primero.


gameplay-harmonica-blow-cue = Orificio { $hole } · Soplar / exhalar
gameplay-harmonica-draw-cue = Orificio { $hole } · Aspirar / inhalar

gameplay-guitar-neck = Diapasón · trastes físicos · dedos sugeridos: 1 índice, 2 medio, 3 anular, 4 meñique · 0 al aire
gameplay-guitar-neck-capo = Diapasón · cejilla { $capo } · dedos sugeridos 1–4 · 0 al aire
gameplay-guitar-neck-now = Ahora { $chord }
gameplay-guitar-neck-next = Siguiente { $chord }

gameplay-piano-hands = Mano izquierda: azul · Mano derecha: ámbar · Do central (C4): verde azulado · Dedos sugeridos: 1 pulgar, 2 índice, 3 corazón, 4 anular, 5 meñique

pause-score-instructions = Selecciona una sección sobre la partitura. Activa Repetir sección para practicar.

pause-score-no-selection = No hay un intervalo seleccionado
pause-score-selection = Repetir { $start }–{ $end } s · Reanuda para practicar

pause-score-section = { $name } · compases { $first }–{ $last } · { $state } ({ $start }–{ $end } s)

pause-achievement-not-assessed = Logro · Sin evaluar


pause-repeat-on = Repetir sección: sí

pause-repeat-off = Repetir sección: no

editor-field-instrument = Instrumento

editor-instrument-harmonica = Armónica

editor-instrument-select-empty = Elige otro instrumento en un documento vacío o crea uno nuevo.

editor-new = Nuevo

editor-new-tooltip = Crear un documento musical nuevo



editor-new-replace-warning = ¿Crear un documento nuevo y descartar las notas y metadatos actuales? Guarda primero si deseas conservarlos.
editor-load-replace-warning = ¿Abrir otro archivo y descartar las notas y metadatos actuales? Guarda primero si deseas conservarlos.

editor-transposed-position-warning = {$count} notas transpuestas {$semitones} semitonos — {$kept} sin cambios (imposibles o sitio ocupado)

dialog-cancel = Cancelar

editor-guitar-setup = Configuración de guitarra
editor-guitar-setup-help = La cuerda 1 es la fila superior. Escribe notas con octava, p. ej. E4 o F#3. Afinar conserva los trastes y cambia los sonidos. Hasta 12 cuerdas independientes; los pares no están vinculados.
editor-guitar-setup-refused = Sin cambios. Usa el modo Editar, notas válidas (C0 o superiores) y 1–12 cuerdas. Borra las notas de una cuerda antes de quitarla; todos los trastes deben seguir siendo tocables.
editor-guitar-string-count = Cuerdas · {$count}
editor-guitar-add-string = Añadir cuerda
editor-guitar-remove-string = Quitar última cuerda
editor-guitar-string-number = Cuerda {$number}

editor-guitar-tuning-custom = Personalizada

note-trainer-score-help = Nota dorada: objetivo · Nota blanca, si aparece: empieza aquí
note-trainer-flute-key-help = Llaves rellenas: pulsa · Llaves delineadas: deja abiertas · Cabeza a la izquierda

note-trainer-piano-hands-help = Posiciones sugeridas de cinco dedos; puedes usar cualquier mano. Tecla dorada: objetivo · Azul: nota detectada
note-trainer-left-hand = Mano izquierda
note-trainer-right-hand = Mano derecha

note-trainer-show-position = Mostrar posición

bending-breath-out = Sopla · exhala ↓
bending-breath-in = Aspira · inhala ↑
bending-target-focus-natural = Agujero {$hole} · {$breath}
bending-target-focus = Agujero {$hole} · {$breath} · {$technique}

trainer-choose-note = Elegir nota
trainer-choose-position = Cuerda / traste
trainer-position = Cuerda {$string} · traste {$fret}
trainer-auto-on = Avance automático: sí
trainer-auto-off = Avance automático: no · repetir objetivo
trainer-release-repeat = Bien. Suelta la nota y vuelve a tocarla.
trainer-board-help = Haz clic en una cuerda y traste para elegir un objetivo. La selección desactiva el avance automático.

trainer-string-only = Cuerda {$string}

trainer-bend-steps = 1 · Estabiliza la nota inicial → 2 · Estira hacia arriba → 3 · Sostén el objetivo
trainer-bend-trace-help = Afinación reciente · el tono sube hacia arriba · banda verde: tolerancia del objetivo
trainer-bend-pitches = {$start} → {$target}
trainer-bend-start-first = Toca y estabiliza {$start} primero; luego estira hacia arriba.
trainer-bend-too-high = Demasiado alto ({$cents} cents). Relaja el estiramiento.
trainer-bend-half = Medio tono (+1 semitono)
trainer-bend-whole = Un tono (+2 semitonos)
trainer-bend-interval = Intervalo del bend

trainer-bend-start-pitch = Nota inicial
trainer-bend-open-string = Elige una nota con traste: este bend requiere presionar un traste.
trainer-position-unavailable = Esa posición no está disponible para este ejercicio.

trainer-chords-tab = Acordes
trainer-chord-choose = Elegir acorde
trainer-chord-play = {$chord} · rasguea las cuerdas no silenciadas
trainer-chord-count = Rasgueos correctos en esta sesión: {$count}
trainer-chord-needs-poly = Este detector oye una nota a la vez. Activa la detección de acordes abajo para evaluar notas simultáneas.
trainer-chord-release = Bien. Silencia las cuerdas y vuelve a rasguear.
trainer-chord-extra = También se oye {$notes}. Revisa las cuerdas silenciadas y los trastes.
trainer-chord-hold = Acorde reconocido. Mantenlo.
trainer-chord-missing = Detectados {$heard}/{$total} tonos · faltan: {$notes}
trainer-chord-diagram-help = Afinación estándar · ○ al aire · × no tocar · 1–4 dedos
trainer-chord-assessment-help = Rasguea la posición marcada de una vez. El entrenador escucha el bajo y cada nota del acorde. Una nota duplicada en otra octava puede dejar de sonar.
trainer-chord-detector = Usar detección de acordes (JIT-MPE)
trainer-chord-board-help = Consulta el diagrama para las cuerdas al aire y silenciadas. El diapasón marca toda la posición.

trainer-reference-playing = Sonando la referencia — tu entrada no se está evaluando.

trainer-pitch-pick-help = Elige una nota en la partitura para repetirla · También puedes usar Tab y Intro · Las notas atenuadas no están disponibles para este ejercicio. Dorado: objetivo · Contorno blanco: nota inicial.

lesson-instrument-title = Lecciones
lesson-instrument-empty = Todavía no hay lecciones instaladas para este instrumento. Elige otro en el menú principal o añade un paquete en Opciones → Lecciones y canciones.
lesson-tree-instrument-title = {$instrument} · Rutas de aprendizaje


song-instrument-bass = Bajo
editor-instrument-bass = Bajo
editor-bass-setup = Configuración del bajo
note-trainer-bass = Bajo
note-trainer-bass-title = Entrenador de notas — Bajo
options-bass-tuning = Afinación del bajo
guitar-tuning-bass-standard = 4 cuerdas · G2 D2 A1 E1
guitar-tuning-bass-five = 5 cuerdas · G2 D2 A1 E1 B0
guitar-tuning-bass-six = 6 cuerdas · C3 G2 D2 A1 E1 B0
guitar-tuning-bass-drop-d = Drop D · G2 D2 A1 D1
instrument-check-title-bass = Tu bajo
instrument-check-intro-bass = Elige tu afinación. Las notas conservan su sonido y pasan a trastes disponibles. La partitura se escribe una octava por encima del sonido. Pulsa una cuerda y silencia las demás; usa una entrada limpia para las notas graves.
instrument-check-chart-bass = Escrito para un bajo en {$tuning}.
instrument-check-chart-bass-capo = Escrito para un bajo en {$tuning}, con cejilla en el traste {$fret}.
gameplay-bass-neck = Diapasón del bajo · los marcadores indican trastes · 0 al aire · toca la cuerda marcada

instrument-check-cost-bass-frets = {$count} nota(s) pasan a otros trastes del bajo

song-instrument-cavaquinho = Cavaquinho
editor-instrument-cavaquinho = Cavaquinho
editor-cavaquinho-setup = Configuración del cavaquinho
note-trainer-cavaquinho = Cavaquinho
note-trainer-cavaquinho-title = Entrenador de notas — Cavaquinho
options-cavaquinho-tuning = Afinación del cavaquinho
guitar-tuning-cavaquinho-brazilian = Brasileña · D5 B4 G4 D4
guitar-tuning-cavaquinho-natural = Brasileña natural · E5 B4 G4 D4
guitar-tuning-cavaquinho-mandolin = Violín / mandolina · E5 A4 D4 G3
guitar-tuning-violin-standard = Estándar · E5 A4 D4 G3
guitar-tuning-viola-standard = Estándar · A4 D4 G3 C3
instrument-check-title-cavaquinho = Tu cavaquinho
instrument-check-intro-cavaquinho = Elige tu tradición de afinación o sigue la partitura. Las notas conservan su sonido y pasan a trastes disponibles. Usa el editor para una afinación personalizada.
instrument-check-chart-cavaquinho = Escrito para cavaquinho en {$tuning}.
instrument-check-chart-cavaquinho-capo = Escrito para cavaquinho en {$tuning}, con cejilla en el traste {$fret}.
instrument-check-cost-cavaquinho-frets = {$count} nota(s) pasan a otros trastes del cavaquinho
gameplay-cavaquinho-neck = Diapasón del cavaquinho · los marcadores indican trastes · 0 al aire · toca la cuerda marcada

# Clarinete soprano Boehm
instrument-clarinet = Clarinete
song-instrument-clarinet = Clarinete
clarinet-setup = Configuración del clarinete
clarinet-bb = Soprano en Si♭ · Boehm
clarinet-a = Soprano en La · Boehm
clarinet-as-written = Seguir cada partitura
clarinet-trainer-title = Entrenador de notas — Clarinete
clarinet-register-tab = Registro · duodécimas
clarinet-register-instruction = Escrito { $start } → { $note }: añade la llave de registro. Mantén los dedos indicados.
clarinet-target-instruction = Toca { $note } escrito · digitación { $fingering }
clarinet-now = Ahora · { $note }
clarinet-next = Próxima nota diferente · { $note }
clarinet-diagram-help = Dorado: presionar o tapar. Círculos: orificios. Óvalos: llaves. T: orificio del pulgar; Register: palanca separada. L/R: dedos izquierdos/derechos. La detección de altura no verifica los dedos.
clarinet-play-help = Clarinete soprano Boehm · registro escrito compatible E3–C6. La partitura muestra notas escritas; el audio y la detección usan el sonido real.
clarinet-editor-help = El teclado y la cuadrícula usan afinación de concierto. La partitura se transporta para clarinete. Registro escrito compatible: E3–C6.
clarinet-setup-rejected = Esta configuración dejaría una nota fuera del registro compatible. Mueve esa nota antes de cambiarla.

clarinet-starts-in = Empieza en { $seconds } s
clarinet-hold = Mantén · quedan { $seconds } s
clarinet-play-now = Toca ahora

editor-wind-invalid = Este instrumento de viento toca una nota compatible a la vez.

# Cuerdas frotadas sin trastes
instrument-violin = Violín
song-instrument-violin = Violín
note-trainer-violin-title = Entrenador de notas — Violín
bowed-kind-string = Elección de cuerda
bowed-target = Toca { $note } · cuerda { $string } · dedo { $finger }
bowed-string-choice = Tocar esta nota en
bowed-string-option = Cuerda { $string } · { $note }
bowed-board-help = Dorado: objetivo y dedo sugerido (0 = cuerda al aire). Azul: altura escuchada proyectada en la cuerda pedida. La detección no verifica cuerda, dedos ni arco. No representa trastes.
bowed-play-help = Cuerdas frotadas sin trastes · la partitura indica el ritmo. Dorado: punto de apoyo; azul: altura escuchada. El arco y la articulación son indicaciones, no técnicas detectadas. Pueden sonar hasta dos cuerdas adyacentes.
bowed-editor-help = Haz clic en una cuerda para colocar su nota al aire o elige una altura. El dedo y la posición son indicaciones opcionales. El arco es independiente; el micrófono no lo verifica.
bowed-pitch = Altura objetivo
bowed-open-clicked = Al aire en la cuerda elegida
bowed-finger = Dedo sugerido
bowed-hand = Posición de la mano
bowed-direction = Dirección del arco
bowed-articulation = Articulación
bowed-unspecified = Sin especificar
bowed-down = Arco abajo
bowed-up = Arco arriba
bowed-detache = Golpes separados
bowed-legato = Legato
bowed-staccato = Staccato
bowed-invalid = La altura o digitación no encaja en esta cuerda, o se solapa con una cuerda incompatible. Selecciona una nota para editar su dedo o posición.
bowed-cents = Afinación · { $cents } cents
bowed-heard = Se oye { $note }

note-trainer-instrument-title = Entrenamiento de notas — { $instrument }

song-instrument-viola = Viola
theme-light = Claro
theme-dark = Oscuro
theme-subtitle = Elige la apariencia de todo Harmonicon.

# Afinador de instrumentos
tuner-title = Afinar instrumentos
tuner-subtitle = Cuerdas al aire · La₄ = 440 Hz
tuner-pluck = Toca solo esta cuerda al aire y silencia las demás.
tuner-string = Cuerda { $number } · { $note }
tuner-restart = Volver a empezar
tuner-permission = Permite el acceso al micrófono para afinar.
tuner-mic-failed = Micrófono no disponible: { $reason }. Revisa la entrada de audio en Opciones.
tuner-no-mic = No hay ningún micrófono conectado. Revisa la entrada de audio en Opciones.
tuner-complete = Todas las cuerdas están afinadas. Selecciona una para comprobarla de nuevo.
tuner-hold = Afinada — deja que siga sonando ({ $percent }%)
tuner-tighten = Sube la afinación — tensa la cuerda poco a poco
tuner-loosen = Baja la afinación — afloja la cuerda poco a poco
tuner-adjust = { $direction } · { $cents } cents · { $frequency } Hz
tuner-target = Cuerda { $number } · { $note } · objetivo: { $frequency } Hz
    { $feedback }
tuner-row = { $selected } Cuerda { $number } · { $note } · { $frequency } Hz { $status }
tuner-tuned = ✓ Afinada
tuner-meter-flat = −50 ¢ · Baja
tuner-meter-center = Afinada
tuner-meter-sharp = Alta · +50 ¢
options-mic-level = Nivel de entrada del micrófono: { $percent }%
tuner-instructions = Selecciona una cuerda. Tócala al aire y deja que suene.
tuner-input = Micrófono: { $device } · Entrada: { $percent }%
tuner-listening = Escuchando — toca al aire la cuerda seleccionada cerca del micrófono.
tuner-unclear = Se ha detectado sonido. Silencia las otras cuerdas y vuelve a tocar.
guitar-tuning-seven-string = Estándar de 7 cuerdas
guitar-tuning-eight-string = Estándar de 8 cuerdas
tuner-current-target = Cuerda { $number } · { $note } · Objetivo: { $frequency } Hz
tuner-string-tile = { $number } { $marker }
    { $note }
tuner-other-note = Nota detectada: { $note }. Comprueba la cuerda seleccionada.
tuner-target-caption = Cuerda { $number } · Objetivo: { $frequency } Hz
tuner-mic-inactive = Micrófono no disponible
tuner-all-tuned = Todas las cuerdas están afinadas
tuner-recheck = Selecciona cualquier cuerda para comprobarla de nuevo.
tuner-check-string = Comprueba la cuerda
tuner-tune-up = Sube la afinación
tuner-tune-down = Baja la afinación
tuner-pitch-detail = { $cents } cents · { $frequency } Hz
tuner-ready = Listo para afinar
tuner-tuning-label = Afinación
tuner-peg-caption = Selecciona una clavija
tuner-tighten-peg = Demasiado baja · Tensa la cuerda
tuner-loosen-peg = Demasiado alta · Afloja la cuerda
tuner-capo-label = Cejilla
tuner-layout-label = Pala
tuner-layout-inline = En línea
tuner-layout-split = A ambos lados
tuner-layout-reverse = En línea invertida

# Digitación de la mano que pisa las cuerdas
editor-fretting-finger = Dedo que pisa la cuerda
editor-finger-index = 1 · Índice
editor-finger-middle = 2 · Corazón
editor-finger-ring = 3 · Anular
editor-finger-little = 4 · Meñique
editor-barre = Cejilla con el dedo
editor-no-barre = Sin cejilla con el dedo

## Voz
song-instrument-voice = Voz
voice-kind-slide = Glisandos
voice-target-instruction = Escucha, luego canta {$note} y sostenla firme
voice-slide-instruction = Canta {$start} y desliza suavemente hasta {$note}
editor-voice-invalid = Una voz canta una nota a la vez, y solo dentro de su tesitura.
options-voice-type = Tipo de voz
voice-type-soprano = Soprano · {$low}–{$high}
voice-type-mezzo = Mezzosoprano · {$low}–{$high}
voice-type-alto = Contralto · {$low}–{$high}
voice-type-tenor = Tenor · {$low}–{$high}
voice-type-baritone = Barítono · {$low}–{$high}
voice-type-bass = Bajo · {$low}–{$high}
instrument-check-title-voice = Tu voz
instrument-check-intro-voice = Una parte cantada se mueve por octavas enteras para ajustarse a tu tipo de voz, elegido en Opciones → Mis instrumentos. Las notas que siguen fuera de tu tesitura se muestran pero no cuentan.
instrument-check-chart-voice = Escrito para {$voice}.
