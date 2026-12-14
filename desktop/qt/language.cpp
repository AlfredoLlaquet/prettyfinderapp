// SPDX-License-Identifier: GPL-3.0-or-later
#include "language.h"
#include <QApplication>
#include <QHash>
#include <QJsonObject>
#include <QLibraryInfo>
#include <QLocale>
#include <QTranslator>
#include <memory>

namespace {
// Source strings double as the fallback. The only maintained translation is
// Spanish. Qt's own dialog catalog is loaded separately when available.
QString active = QStringLiteral("en");
QTranslator *nativeSpanish = nullptr;
const QHash<QByteArray, QString> &spanish()
{
    static const QHash<QByteArray, QString> strings{
        {"%1 files scanned", "%1 archivos examinados"}, {"1 file scanned", "1 archivo examinado"},
        {"%1 matches", "%1 coincidencias"}, {"1 match", "1 coincidencia"},
        {"%1 errors", "%1 errores"}, {"1 error", "1 error"},
        {"%1 warnings", "%1 avisos"}, {"1 warning", "1 aviso"},
        {"Warning", "Aviso"}, {"Error", "Error"},
        {"Check the recovered Word text against the original document.",
         "Compara el texto recuperado de Word con el documento original."},
        // AcWrd2Tx sends one explanation per line. Keep each translation
        // independent so a document can report several recovery problems.
        {"Some field markers do not match. The text around those fields may be incomplete.",
         "Algunos marcadores de campo no coinciden. Puede faltar texto cerca de esos campos."},
        {"An unpaired UTF-16 surrogate was replaced with the Unicode replacement character.",
         "AcWrd2Tx ha sustituido una secuencia UTF-16 incompleta por el carácter de sustitución de Unicode."},
        {"AcWrd2Tx kept the stored order of Arabic or Hebrew text. Older files may store letters in display order.",
         "AcWrd2Tx ha conservado el orden en que se guardó el texto árabe o hebreo. Algunos archivos antiguos guardan las letras en el orden en que aparecen en pantalla."},
        {"The selected code page leaves some bytes undefined. Each appears as a Unicode replacement character.",
         "La página de códigos seleccionada no define algunos bytes. En su lugar aparece el carácter de sustitución de Unicode."},
        {"An older Mac Roman currency sign may represent a euro sign on newer systems.",
         "Un símbolo monetario de una versión antigua de Mac Roman puede representar el euro en sistemas más modernos."},
        {"A Mac Roman euro sign may represent a currency sign from an older system.",
         "El signo del euro de Mac Roman puede corresponder a un símbolo monetario de un sistema anterior."},
        {"AcWrd2Tx could not identify some Macintosh symbols. It used a replacement character for each one.",
         "AcWrd2Tx no ha podido identificar algunos símbolos de Macintosh. En su lugar ha usado un carácter de sustitución."},
        {"AcWrd2Tx omitted an unrecognized control character.",
         "AcWrd2Tx ha omitido un carácter de control que no ha podido identificar."},
        {"The document contains control characters that may have depended on a particular text encoding.",
         "El documento contiene caracteres de control que podrían depender de una codificación específica."},
        {"The document uses private Unicode characters. Their appearance may depend on the original font.",
         "El documento contiene caracteres Unicode de uso privado. Su aspecto puede depender de la fuente original."},
        {"Two extra paragraph marks follow the notes and headers. AcWrd2Tx kept only the declared text.",
         "Hay dos marcas de párrafo adicionales tras las notas y los encabezados. AcWrd2Tx ha conservado solo el texto que figura en el índice del documento."},
        {"AcWrd2Tx inferred Japanese from the document's font table. Some symbols may differ.",
         "Por las fuentes del documento, AcWrd2Tx ha deducido que el texto está en japonés. Algunos símbolos pueden variar."},
        {"AcWrd2Tx replaced an unrecognized Japanese character with U+FFFD.",
         "AcWrd2Tx ha sustituido un carácter japonés que no ha podido identificar por el carácter de sustitución de Unicode (U+FFFD)."},
        {"AcWrd2Tx inferred Traditional Chinese from the document's header and fonts. Some symbols may differ.",
         "Por la cabecera y las fuentes del documento, AcWrd2Tx ha deducido que el texto está en chino tradicional. Algunos símbolos pueden variar."},
        {"AcWrd2Tx replaced an unrecognized Traditional Chinese character with U+FFFD.",
         "AcWrd2Tx ha sustituido un carácter chino tradicional que no ha podido identificar por el carácter de sustitución de Unicode (U+FFFD)."},
        {"AcWrd2Tx used the document's language and font information. Some characters may differ.",
         "AcWrd2Tx ha usado la información sobre el idioma y las fuentes del documento. Algunos caracteres pueden variar."},
        {"AcWrd2Tx could not verify some Word 6 or Word 95 table formatting. Rows may run together.",
         "AcWrd2Tx no ha podido comprobar el formato de algunas tablas de Word 6 o Word 95. Es posible que se hayan unido varias filas."},
        {"The Word header has a nonstandard extension. AcWrd2Tx used the common text records.",
         "La cabecera del archivo de Word contiene una extensión no estándar. AcWrd2Tx ha usado los registros de texto comunes a las distintas versiones."},
        {"Word recorded tracked deletions. The recovered text may include deleted passages. Review it before sharing.",
         "El control de cambios de Word registró eliminaciones. El texto recuperado puede incluir pasajes borrados. Revísalo antes de compartirlo."},
        {"A Word story index is missing. Extra paragraph marks or unused text may remain.",
         "Falta el índice de una sección del documento de Word. Pueden quedar marcas de párrafo adicionales o fragmentos de texto en desuso."},
        {"Word for OS/2 support is experimental. Hidden text and tracked deletions may appear.",
         "La lectura de archivos de Word para OS/2 es experimental. Pueden aparecer texto oculto y pasajes borrados con el control de cambios."},
        {"Early Word for Windows support is experimental. Hidden text and tracked deletions may appear.",
         "La lectura de archivos de las primeras versiones de Word para Windows es experimental. Pueden aparecer texto oculto y pasajes borrados con el control de cambios."},
        {"AcWrd2Tx omitted the separate glossary in this template.",
         "AcWrd2Tx ha omitido el glosario independiente de esta plantilla."},
        {"AcWrd2Tx interprets byte 160 as a nonbreaking space in this OS/2 document.",
         "AcWrd2Tx interpreta el byte 160 de este documento de OS/2 como un espacio de no separación."},
        {"The document language suggests the encoding. Individual fonts may differ.",
         "AcWrd2Tx ha deducido la codificación a partir del idioma del documento. Algunas fuentes pueden usar otra codificación."},
        {"The document language is uncertain. All printable stories use only ASCII bytes.",
         "No se ha podido determinar el idioma del documento. Todo el texto imprimible usa caracteres ASCII."},
        {"AcWrd2Tx could not verify some table boundaries. Tabs may replace row endings.",
         "AcWrd2Tx no ha podido comprobar los límites de algunas tablas. Pueden aparecer tabulaciones en lugar de finales de fila."},
        {"SCO Xenix Word support is experimental. Only ASCII text has been checked. Hidden text may appear.",
         "La lectura de archivos de Word para SCO Xenix es experimental. Solo se ha comprobado el texto ASCII. Puede aparecer texto oculto."},
        {"Word for DOS support is experimental. Printer symbols, hidden text and note placement may differ.",
         "La lectura de archivos de Word para DOS es experimental. Pueden variar los símbolos de impresora, el texto oculto y la posición de las notas."},
        {"No DOS code page is recorded. All text bytes are in the ASCII range.",
         "El documento no indica qué página de códigos de DOS usa. Todo el texto está en el intervalo ASCII."},
        {"AcWrd2Tx could not verify some paragraph formatting. Table rows or cells may run together.",
         "AcWrd2Tx no ha podido comprobar el formato de algunos párrafos. Es posible que se hayan unido filas o celdas de una tabla."},
        {"AcWrd2Tx ignored extra field markers inside instructions after checking the document's field index.",
         "Tras comprobar el índice de campos del documento, AcWrd2Tx ha omitido los marcadores de campo adicionales dentro de las instrucciones."},
        {"Classic Macintosh Word support is experimental. AcWrd2Tx assumes Mac Roman for most text. Other fonts may change the meaning of characters. Hidden text may appear.",
         "La lectura de archivos de Word para Macintosh clásico es experimental. AcWrd2Tx interpreta la mayor parte del texto con la codificación Mac Roman. Otras fuentes pueden cambiar el significado de los caracteres. Puede aparecer texto oculto."},
        {"AcWrd2Tx could not verify the Macintosh font records and used Mac Roman throughout.",
         "AcWrd2Tx no ha podido comprobar los registros de fuentes de Macintosh y ha usado Mac Roman para todo el documento."},
        {"This resembles a Word 1 document for Macintosh. AcWrd2Tx assumes Mac Roman and reads notes in storage order.",
         "El documento parece de Word 1 para Macintosh. AcWrd2Tx usa la codificación Mac Roman y lee las notas en el orden en que se guardaron."},
        {"The input has no recognized Word document signature.",
         "El archivo no contiene ninguna de las firmas de Word que reconoce AcWrd2Tx."},
        {"&File", "&Archivo"}, {"&Help", "A&yuda"}, {"&Language", "&Idioma"}, {"&Search", "&Buscar"},
        {"About Pretty Finder™", "Acerca de Pretty Finder™"},
        {"View", "Vista"}, {"Result view", "Vista de resultados"},
        {"File names", "Nombres de archivo"}, {"File paths", "Rutas de archivo"}, {"Folder tree", "Árbol de carpetas"},
        {"Exclude subdirectories", "Excluir subcarpetas"},
        {"Directory", "Directorio"}, {"Directory:", "Directorio:"},
        {"Previous files", "Archivos anteriores"}, {"Next files", "Archivos siguientes"},
        {"Files %1–%2 of %3", "Archivos %1–%2 de %3"},
        {"Previous matches", "Coincidencias anteriores"}, {"Next matches", "Coincidencias siguientes"},
        {"Messages %1–%2 of %3", "Mensajes %1–%2 de %3"},
        {"Previous messages", "Mensajes anteriores"}, {"Next messages", "Mensajes siguientes"},
        {"The temporary result store could not be used.", "No se ha podido acceder al almacenamiento temporal de resultados."},
        {"Search input is too long.", "El texto de búsqueda es demasiado largo."},
        {"Copy match", "Copiar coincidencia"}, {"Copying match…", "Copiando coincidencia…"},
        {"Save match…", "Guardar coincidencia…"}, {"Saving match…", "Guardando coincidencia…"},
        {"Saved match", "Coincidencia guardada"}, {"The matching text could not be saved.", "No se ha podido guardar el texto de la coincidencia."},
        {"Copied match", "Coincidencia copiada"}, {"Previous part", "Parte anterior"}, {"Next part", "Parte siguiente"},
        {"Showing part %1 of %2", "Parte %1 de %2"},
        {"The matching text could not be copied.", "No se ha podido copiar el texto de la coincidencia."},
        {"Pretty Finder™ succeeds Hello Needle, which grew out of Clapgrep by Leopold Luley and contributors.",
         "Pretty Finder™ es el sucesor de Hello Needle, que nació a partir de Clapgrep, de Leopold Luley y sus colaboradores."},
        {"Pretty Finder™ logo", "Logotipo de Pretty Finder™"},
        {"Browse…", "Examinar…"}, {"Cancel search", "Cancelar búsqueda"}, {"Cancel", "Cancelar"},
        {"Pause search", "Pausar búsqueda"}, {"Resume search", "Reanudar búsqueda"},
        {"Pause", "Pausar"}, {"Resume", "Reanudar"},
        {"Pausing… %1", "Pausando… %1"}, {"Paused · %1", "En pausa · %1"}, {"Resuming… %1", "Reanudando… %1"},
        {"Case sensitive", "Distinguir mayúsculas y minúsculas"}, {"Choose a folder", "Elegir una carpeta"},
        {"Choose a folder.", "Selecciona una carpeta."}, {"Choose a local folder", "Elige una carpeta local"},
        {"Choose folder…", "Elegir carpeta…"}, {"Close", "Cerrar"},
        {"Created and directed by Alfredo Llaquet-Alsina.", "Creado y dirigido por Alfredo Llaquet-Alsina."},
        {"Implemented by ChatGPT.", "Implementado por ChatGPT."},
        {"Details…", "Detalles…"}, {"Document preview", "Vista previa del documento"}, {"Document", "Documento"},
        {"Enter a word or phrase.", "Introduce una palabra o frase."},
        {"Find", "Buscar"}, {"Fit", "Ajustar"}, {"Fit page", "Ajustar página"}, {"Focus search field", "Ir al campo de búsqueda"},
        {"Folder", "Carpeta"}, {"For example, *.md", "Por ejemplo, *.md"},
        {"You may modify and redistribute Pretty Finder™ under the GNU General Public License, version 3 only. The program comes without a warranty.",
         "Puedes modificar y redistribuir Pretty Finder™ conforme a la versión 3 de la Licencia Pública General de GNU. Solo se aplica esa versión. El programa se distribuye sin garantía."},
        {"Include hidden files", "Incluir archivos ocultos"}, {"Include ignored files", "Incluir archivos ignorados"},
        {"License files", "Archivos de licencia"}, {"License text", "Texto de la licencia"}, {"Licenses", "Licencias"},
        {"Loading page…", "Cargando página…"}, {"Loading preview…", "Cargando vista previa…"},
        {"Next", "Siguiente"}, {"Next page", "Página siguiente"},
        {"Next document", "Documento siguiente"}, {"Next match", "Coincidencia siguiente"},
        {"Previous match", "Coincidencia anterior"}, {"Previous document", "Documento anterior"},
        {"%1 or %2", "%1 o %2"},
        {"Open TheCrumbs.org in your browser", "Abrir TheCrumbs.org en tu navegador"},
        {"Open original", "Abrir original"}, {"Open this file in its usual application.", "Abrir el archivo en su aplicación habitual."},
        {"Options", "Opciones"}, {"PDF page rendering requires Poppler (pdftoppm).", "La vista de páginas PDF requiere Poppler (pdftoppm)."},
        {"PDF page", "Página PDF"}, {"Page %1 of %2", "Página %1 de %2"}, {"Path filter", "Filtro de ruta"}, {"Preview", "Vista previa"},
        {"Previous", "Anterior"}, {"Previous page", "Página anterior"},
        {"Quit", "Salir"}, {"Read Alfredo Llaquet-Alsina's Crumbs at TheCrumbs.org", "Lee Crumbs de Alfredo Llaquet-Alsina en TheCrumbs.org"},
        {"Ready to search.", "Todo listo para buscar."}, {"Regular expression", "Expresión regular"},
        {"Results", "Resultados"}, {"Search canceled.", "Búsqueda cancelada."}, {"Search details", "Detalles de la búsqueda"},
        {"Search file names", "Buscar en los nombres de archivo"}, {"Search in", "Buscar en"},
        {"Search inside local documents.", "Busca en el contenido de documentos locales."},
        {"Search options", "Opciones de búsqueda"}, {"Search query", "Texto de búsqueda"},
        {"Search readable text or the saved HTML and Markdown markup.", "Buscar en el texto legible o en el código HTML y Markdown guardado."},
        {"Search results", "Resultados de la búsqueda"}, {"Search", "Buscar"}, {"Searching… %1", "Buscando… %1"},
        {"Select a result to read the passage.", "Selecciona un resultado para leer el pasaje."},
        {"Show page", "Ver página"}, {"Show text", "Ver texto"},
        {"Source", "Código fuente"}, {"The PDF page could not be rendered.", "No se ha podido mostrar la página del PDF."},
        {"The license text could not be opened.", "No se ha podido abrir el texto de la licencia."},
        {"The original file could not be opened.", "No se ha podido abrir el archivo original."},
        {"The search worker could not be started.", "No se ha podido iniciar el proceso de búsqueda."},
        {"The search worker stopped unexpectedly.", "El proceso de búsqueda se ha detenido de forma inesperada."},
        {"The worker response is too large.", "La respuesta del proceso de búsqueda es demasiado grande."},
        {"The worker returned an unreadable response.", "La respuesta del proceso de búsqueda no se puede leer."},
        {"The worker stopped before the search finished.", "El proceso se ha detenido antes de terminar la búsqueda."},
        {"This document contains no previewable text.", "Este documento no contiene texto que pueda mostrarse."},
        {"Word or phrase", "Palabra o frase"}, {"Zoom in", "Ampliar"}, {"Zoom out", "Reducir"},
        {"File name", "Nombre de archivo"}, {"Line %1", "Línea %1"}, {"Page %1", "Página %1"},
        {"Slide %1", "Diapositiva %1"}, {"Paragraph %1", "Párrafo %1"}, {"Heading %1", "Encabezado %1"},
        {"Table %1, row %2, column %3", "Tabla %1, fila %2, columna %3"}, {"Passage %1", "Pasaje %1"},
        {"Invalid search request.", "La solicitud de búsqueda no es válida."},
        {"Invalid search expression or path filter.", "La expresión de búsqueda o el filtro de ruta no son válidos."},
        {"The search folder is unavailable.", "La carpeta de búsqueda no está disponible."},
        {"The file could not be read.", "No se ha podido leer el archivo."},
        {"This file format or variant is unsupported.", "Este formato de archivo o variante no es compatible."},
        {"The document exceeds the reader’s limits.", "El documento supera los límites de lectura."},
        {"The selected location is no longer available.", "La ubicación seleccionada ya no está disponible."},
        {"The document has changed. Repeat the search.", "El documento ha cambiado. Repite la búsqueda."},
        {"A required document reader is unavailable.", "Falta un lector necesario para este documento."},
        {"The document is encrypted or password-protected.", "El documento está cifrado o protegido con contraseña."},
        {"The PDF has no searchable text layer.", "El PDF carece de una capa de texto que permita búsquedas."},
        {"The text encoding is unsupported.", "La codificación del texto no es compatible."},
        {"The document could not be decoded.", "No se ha podido interpretar el documento."},
        {"Select folder", "Seleccionar carpeta"}, {"Look in:", "Buscar en:"}, {"Folder:", "Carpeta:"},
        {"Settings…", "Preferencias…"}, {"Settings", "Preferencias"},
        {"Performance", "Rendimiento"}, {"Advanced", "Opciones avanzadas"},
        {"Search workers", "Hilos de búsqueda"}, {"Automatic (1 worker)", "Automático (1 hilo)"},
        {"Automatic (%1 workers)", "Automático (%1 hilos)"}, {"Automatic (%1)", "Automático (%1)"},
        {"Simultaneous PDF conversions", "Conversiones simultáneas de PDF"},
        {"Each PDF conversion uses one search worker.", "Cada conversión de PDF ocupa un hilo de búsqueda."},
        {"Changes apply to the next search.", "Los cambios se aplican a la próxima búsqueda."}
    };
    return strings;
}
}

namespace pf {
void setLanguage(const QString &localeName)
{
    const QString code = localeName.trimmed().toLower().section(QLatin1Char('-'), 0, 0).section(QLatin1Char('_'),0,0).section(QLatin1Char('.'),0,0);
    active = code == QStringLiteral("es") ? QStringLiteral("es") : QStringLiteral("en");
    QLocale::setDefault(QLocale(localeName.isEmpty() || (code != "en" && code != "es") ? active : localeName));
    if (nativeSpanish && qApp) {
        qApp->removeTranslator(nativeSpanish);
        delete nativeSpanish;
        nativeSpanish = nullptr;
    }
    if (active == "es" && qApp) {
        auto *t = new QTranslator(qApp);
        if (t->load(QStringLiteral("qtbase_es"), QLibraryInfo::path(QLibraryInfo::TranslationsPath))) {
            qApp->installTranslator(t);
            nativeSpanish = t;
        } else delete t;
    }
}
QString currentLanguage() { return active; }
QString systemLanguage(const QStringList &uiLanguages)
{
    return uiLanguages.isEmpty() ? QStringLiteral("en") : uiLanguages.constFirst();
}
QString ui(const char *english)
{
    if (active == "es") {
        const auto it = spanish().constFind(english);
        if (it != spanish().cend()) return it.value();
    }
    return QString::fromUtf8(english);
}

QString locationLabel(const QJsonObject &loc, const QString &fallback)
{
    if (loc.value("filename").toBool()) return ui("File name");
    if (loc.contains("cell")) return loc.value("sheet").toString() + QStringLiteral(" · ") + loc.value("cell").toString();
    if (loc.contains("page")) return ui("Page %1").arg(loc.value("page").toInteger());
    if (loc.contains("slide")) return ui("Slide %1").arg(loc.value("slide").toInteger());
    if (loc.contains("table") && loc.contains("row") && loc.contains("column"))
        return ui("Table %1, row %2, column %3").arg(loc.value("table").toInteger()).arg(loc.value("row").toInteger()).arg(loc.value("column").toInteger());
    if (loc.contains("line")) return ui("Line %1").arg(loc.value("line").toInteger());
    if (loc.contains("paragraph")) return ui("Paragraph %1").arg(loc.value("paragraph").toInteger());
    if (loc.value("role") == "paragraph") return ui("Paragraph %1").arg(quint64(loc.value("index").toInteger()) + 1);
    if (loc.value("role") == "heading") return ui("Heading %1").arg(quint64(loc.value("index").toInteger()) + 1);
    if (active == "en" && !fallback.isEmpty()) return fallback;
    return ui("Passage %1").arg(quint64(loc.value("index").toInteger()) + 1);
}

QString workerError(const QJsonObject &event)
{
    const QString code = event.value("code").toString();
    static const QHash<QString, const char *> errors{
        {"request", "Invalid search request."}, {"query", "Invalid search expression or path filter."},
        {"folder", "The search folder is unavailable."}, {"walk", "The file could not be read."},
        {"read", "The file could not be read."}, {"unreadable_document", "The file could not be read."},
        {"format", "This file format or variant is unsupported."}, {"unsupported_document", "This file format or variant is unsupported."},
        {"limit", "The document exceeds the reader’s limits."}, {"too_large", "The document exceeds the reader’s limits."},
        {"resource_limit", "The document exceeds the reader’s limits."}, {"location", "The selected location is no longer available."},
        {"changed", "The document has changed. Repeat the search."}, {"tool_missing", "A required document reader is unavailable."},
        {"missing_decoder", "A required document reader is unavailable."}, {"protected", "The document is encrypted or password-protected."},
        {"encrypted_document", "The document is encrypted or password-protected."}, {"no_text_layer", "The PDF has no searchable text layer."},
        {"unsupported_encoding", "The text encoding is unsupported."}, {"invalid_document", "The document could not be decoded."},
        {"corrupt_document", "The document could not be decoded."}
    };
    QString details = event.value("message").toString().trimmed();
    const auto prefix = code + QStringLiteral(": ");
    if (!code.isEmpty() && details.startsWith(prefix)) details.remove(0, prefix.size());
    if (active == "en" && !details.isEmpty()) return details;
    if (active == "es") details = spanish().value(details.toUtf8(), details);
    const QString category = ui(errors.value(code, "The document could not be decoded."));
    if (!details.isEmpty() && details != category)
        return category + QLatin1Char('\n') + details;
    return category;
}

QString workerWarning(const QJsonObject &event)
{
    const auto details = event.value("message").toString().trimmed();
    if (event.value("code") != "word_recovery") return details;
    QStringList lines{ui("Check the recovered Word text against the original document.")};
    for (const auto &line : details.split(QLatin1Char('\n'), Qt::SkipEmptyParts))
        lines << (active == "es" ? spanish().value(line.toUtf8(), line) : line);
    return lines.join(QLatin1Char('\n'));
}
}
