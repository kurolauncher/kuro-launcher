import type { PrivacyText } from ".";

export const privacy: PrivacyText = {
  seoTitle: "Política de privacidad | Kuro Launcher",
  seoDescription:
    "Qué recogen Kuro Launcher y kurolauncher.xyz, por qué, quién lo recibe y cómo desactivarlo: estadísticas de uso, Microsoft Clarity y clips compartidos.",
  title: "Política de privacidad",
  updated: "Última actualización: 31 de diciembre de 2026",
  markdown: `Kuro no necesita cuenta. Tu biblioteca, tus clips y tus ajustes se quedan en tu PC, salvo que decidas compartir algo. La aplicación envía algunas estadísticas de uso solo si lo aceptas, y esta web mide sus visitas.

Esta página cubre la aplicación Kuro y kurolauncher.xyz. Ambas las gestiona el equipo de Kuro Launcher, con el que puedes contactar en [Discord](https://discord.gg/mnvFkqQ7j).

## Estadísticas de uso que envía la aplicación

No se envía nada hasta que digas que sí. Kuro lo pregunta una vez, en el primer inicio o tras actualizar desde una versión anterior. Antes de la versión 2.1, estas estadísticas se enviaban salvo que las desactivaras.

Nos dicen cuántas personas usan Kuro, qué versiones y qué debemos mejorar. Cada envío contiene:

- un identificador aleatorio creado para tu instalación, que no está vinculado a ningún nombre, correo ni cuenta de juego
- la versión de Kuro, tu sistema (Windows, macOS o Linux) y tu canal de actualización
- el inicio de Kuro y, después, una señal al día mientras siga abierto
- los juegos que inicias desde Kuro, por su título, y el launcher del que vienen
- el título de cada juego que Kuro ve en marcha, aunque lo hayas iniciado desde otro sitio, y los minutos jugados. Los juegos que ocultas de tu estado de Discord no se envían.
- cuándo se guarda un clip, si fue automático y de qué juego. El clip en sí nunca se envía.

Nuestro servidor añade la fecha, la hora y tu país. El país se deduce de tu dirección IP, que no guardamos.

Cuando abres la ficha de un juego, Kuro también pregunta a nuestro servidor cuánto se tarda en terminarlo. Esto empieza cuando has respondido a la pregunta anterior, aunque hayas rechazado las estadísticas. Esa petición contiene el título del juego o su número de Steam, sin tu identificador de instalación. Nuestro servidor obtiene la respuesta de IGDB, que no recibe nada sobre ti.

**Para cambiar de opinión:** Ajustes → Avanzado. «Compartir estadísticas de uso» activa o desactiva las estadísticas, y «Tiempo para terminar un juego» tiene su propio interruptor.

Los totales que muestra esta web, como los jugadores activos o las partidas iniciadas, salen de estas estadísticas. Nunca muestran a un jugador concreto.

## Lo que se queda en tu PC

Tu biblioteca, tu historial de juego, tus clips, tus capturas y tus ajustes se guardan en tu ordenador. Los comandos de voz usan el reconocimiento de voz de Windows sin conexión, así que tu voz no se nos envía.

## Servicios con los que contacta la aplicación

Para funcionar, Kuro se conecta directamente a otros servicios. Como cualquier web que visitas, ven tu dirección IP y aplican su propia política de privacidad.

- **Tiendas y editoras de juegos**, como Steam, Epic Games, Riot Games y Roblox, para carátulas, noticias, precios, logros y estadísticas. Si añades una clave de Steam, solo se usa con Steam.
- **Riot Games, para los clips de VALORANT**, solo si activas esta opción. Está desactivada por defecto. Tras una partida, Kuro usa entonces tu sesión de Riot para leer el historial y corregir tus clips. Tu sesión solo se envía a Riot, nunca a nosotros. Riot no ha aprobado este uso, así que puede haber un riesgo para tu cuenta.
- **Otras bases de datos de juegos**, como ProtonDB, SteamGridDB y CheapShark, para compatibilidad, imágenes y ofertas.
- **GitHub**, para descargar Kuro y sus actualizaciones.
- **Discord**, para mostrar en tu perfil el juego al que estás jugando. Puedes desactivarlo en los ajustes de Kuro.

## Cuando compartes un clip

Un clip solo sale de tu PC si pulsas el botón de compartir o el de Discord.

- **Enlace para compartir:** el archivo se envía a Litterbox, que lo guarda hasta 72 horas. Si Litterbox no responde, se envía a Uguu, durante unas 3 horas. Cualquiera que tenga el enlace puede ver el clip.
- **Streamable:** si has añadido tu cuenta de Streamable, los clips se envían allí y se quedan hasta que los borres. Tu contraseña se guarda en tu PC, y cifrada en Windows.
- **Discord:** el archivo se envía al canal que hayas configurado.

## Esta web

Usamos **Microsoft Clarity** para ver cómo se usa la web y corregir lo que no funciona. Registra las páginas que ves, tus clics, el desplazamiento y los movimientos del ratón, tu tipo de dispositivo y navegador, y tu país. Con eso podemos reproducir una visita. La web no tiene formularios y nunca pide tu nombre ni tu correo.

Microsoft indica que Clarity conserva las grabaciones 30 días, y los mapas de calor y algunas grabaciones hasta 9 meses. Clarity usa cookies para reconocer a un visitante que vuelve.

- **En el Espacio Económico Europeo, el Reino Unido y Suiza**, Clarity solo se carga si lo aceptas. Tu país nos lo indica Cloudflare, y no lo guardamos.
- **En otros países**, Clarity se carga con la página.

Tu respuesta se guarda seis meses en tu navegador. Puedes cambiarla en cualquier momento con «Grabación de visitas», al final de cada página: si lo rechazas, Clarity se detiene y se borran sus cookies.

Si Global Privacy Control está activado en tu navegador, no cargamos Clarity, salvo que lo aceptes tú. La web funciona igual sin él. Consulta también la [declaración de privacidad de Microsoft](https://www.microsoft.com/privacy/privacystatement).

La web y nuestro servidor de estadísticas están alojados en **Cloudflare**, que procesa direcciones IP para mostrar las páginas y bloquear ataques. Las descargas vienen de **GitHub**.

## Por qué usamos estos datos y durante cuánto tiempo

Las estadísticas de la aplicación, y Clarity donde lo pedimos, se basan en tu consentimiento, que puedes retirar en cualquier momento. Para lo demás, nos basamos en nuestro interés legítimo en entender cómo se usan Kuro y su web, y en mejorarlos. No vendemos estos datos ni mostramos publicidad.

Borramos cada estadística de uso a los 13 meses, y el registro de tu instalación 13 meses después de la última vez que usaste Kuro. Después solo guardamos totales generales, como el número de partidas iniciadas. Puedes pedir que borremos las tuyas en cualquier momento.

Microsoft, Cloudflare y GitHub pueden procesar datos fuera de tu país, también en Estados Unidos.

## Tus derechos

Según dónde vivas, puedes pedir ver, corregir o borrar tus datos, u oponerte a su uso. En la Unión Europea también puedes reclamar ante tu autoridad de protección de datos (en España, la AEPD).

Como las estadísticas no llevan ningún nombre, necesitamos tu identificador de instalación para encontrar las tuyas. En Windows, es el valor \`install_id\` de este archivo:

\`%APPDATA%\\com.personal.steamlauncher\\launcher_data.json\`

Envíalo a un miembro del equipo por mensaje privado en [Discord](https://discord.gg/mnvFkqQ7j), no en un canal público. Envía solo ese valor: el archivo también contiene tus otros ajustes.

## Cambios

Si cambia lo que recogemos, actualizaremos esta página y su fecha. El [código fuente de Kuro es público](https://github.com/Kurolauncher/kuro-launcher), así que puedes comprobar qué envía la aplicación.`,
};
