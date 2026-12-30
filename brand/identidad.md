# SOLES · identidad

**Nombre:** SOLES  
**Tagline:** «Tu dinero, sin vueltas.»  
**Personaje:** el **Inti**, sol inca con gafas de sol, sonrisa chueca, orejeras doradas con chakana y rayos rosas, naranjas y amarillos.

El logo es la parte más colorida y expresiva de la marca: un Inti luminoso, pop y andino que funciona como acento. La interfaz que lo rodea es su opuesto complementario: **noche serrana**, ordenada, sobria y rápida. El contraste hace que el oro, el rosa y el turquesa del Inti destaquen sin competir con las cifras.

## Paleta de interfaz

| Uso | Hex |
|---|---|
| Fondo general | `#0B1020` |
| Barra lateral / zona de navegación | `#0C1324` |
| Tarjeta / superficie principal | `#141C2E` |
| Superficie secundaria (inputs, chips) | `#1C273D` |
| Superficie elevada / pistas de progreso | `#27344F` |
| Texto principal | `#F5F3EC` |
| Texto secundario | `#9AA7BF` |
| Acento / acción principal | `#C7F36B` |
| Texto sobre acento | `#14210A` |
| Violeta / transferencias y foco | `#9B8CFF` |
| Peligro / gasto / aviso | `#FF7E8C` |
| Aviso cálido | `#F5BE70` |
| Bordes y separadores | `#2A3652` |
| Fondo del panel de saldo | `#152635` |

La interfaz usa superficies redondeadas (14–22 pt), bordes finos de 1 pt y espaciado generoso. Los números viven en tarjetas oscuras; el acento lima se reserva para la acción principal, los ingresos y el progreso. No hay sombras duras ni tramas en el chrome de la interfaz.

## Tipografía

- **Titulares, cifras y etiquetas:** Sora (SIL Open Font License 1.1), pesos Bold y SemiBold.
- **Texto, controles y datos secundarios:** Manrope (SIL Open Font License 1.1), pesos Medium, SemiBold y Bold.

Las dos familias se embeben como pesos estáticos para que Android y escritorio no dependan de red ni del peso variable del sistema. Archivos y licencias: `crates/soles-desktop/assets/fonts/` y `android/app/src/main/res/font/` + `android/app/src/main/assets/licenses/`.

## El logo

- `soles_icon.png`: icono cuadrado redondeado con el Inti sobre cielo turquesa; es el icono de Android.
- `soles_logo.png`: versión 1024 × 1024 del icono para usos grandes.
- `soles_lockup.png`: composición horizontal del icono, la palabra y el tagline; se usa en la cabecera de ambas apps.
- `soles_wordmark.png`: lockup sobre fondo crema para usos externos.
- `soles_wordmark_pop.png`: recorte transparente de la palabra y el tagline para las interfaces.
- `inti_hero.png`: personaje transparente para héroes, estados vacíos y la barra lateral.

La app de escritorio y Android cargan las ilustraciones embebidas; no dependen de red ni de archivos externos.

## Uso

- El Inti con gafas es el icono de Android y aparece en la ventana de escritorio. La interfaz oscura le sirve de escenario; no se recolorea ni se le aplican filtros.
- No usar la marca para sugerir respaldo o afiliación con bancos, Yape, Plin ni con el Estado peruano.
- El personaje es una ilustración original del proyecto. No se copiaron personajes, logotipos ni recursos de terceros.
- El nombre fue asignado por el propietario del proyecto. No se ha hecho todavía una búsqueda formal de antecedentes marcarios ni reserva de dominio; hacerla antes de una campaña pública.
