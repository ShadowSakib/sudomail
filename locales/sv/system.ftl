# Updates: what Settings and the update's card say while checking or installing, and after.
system-update-not-here = Den här versionen uppdaterar inte sig själv.
system-update-not-here-notice = Den här versionen uppdaterar inte sig själv. Hämta Sudomail från sudomail.app för att få uppdateringar.
system-update-checking = Söker efter uppdateringar…
# Linux: while the system installs the newer version.
system-update-installing = Uppdaterar…
# $version is the new version's number, as "1.4.0".
system-update-ready = Sudomail { $version } är klar.
system-update-available = Sudomail { $version } är tillgänglig.
system-update-current = Sudomail är uppdaterad.
system-update-check-failed = Det gick inte att söka efter uppdateringar.
# $error is one of the system-update-error messages below, or the system's own words.
system-update-check-failed-notice = Det gick inte att söka efter uppdateringar: { $error }.
system-update-install-failed = Det gick inte att uppdatera.
system-update-install-failed-notice = Det gick inte att uppdatera Sudomail: { $error }.
# The update's card.
system-update-card-checking = Söker efter uppdateringar…
system-update-card-current = Redan uppdaterad
system-update-card-ready = Sudomail { $version } är klar. Starta om för att uppdatera.

# Why an update could not be checked or installed, after "Couldn’t check for updates: ".
system-update-error-bad-version = uppdateringens version är inte ett versionsnummer
system-update-error-not-ours = uppdateringen kommer inte från Sudomails utgåvor
system-update-error-no-checksum = uppdateringen saknar giltig kontrollsumma
system-update-error-not-here = den här versionen uppdaterar inte sig själv
system-update-error-not-bundle = körs inte från Sudomail.app
system-update-error-asking = vid frågan om den senaste versionen
system-update-error-reading = vid läsning av den senaste versionen
system-update-error-no-folder = ingen mapp
system-update-error-folder = Sudomail kan inte uppdatera sig själv i { $folder }
system-update-error-no-home = ingen hemmapp
system-update-error-making-folder = när uppdateringsmappen skulle skapas
system-update-error-too-large = uppdateringen är för stor
system-update-error-damaged = uppdateringen är skadad (kontrollsumman stämmer inte)
system-update-error-not-signed = uppdateringen är inte signerad av Sudomail
system-update-error-not-notarized = uppdateringen är inte notariserad
system-update-error-wrong-version = uppdateringen är inte version { $version }
system-update-error-quarantine = när uppdateringens karantän skulle tas bort
system-update-error-system-installs = det här systemet installerar uppdateringar självt
system-update-error-downloading = vid hämtning av uppdateringen
system-update-error-saving = när uppdateringen skulle sparas
system-update-error-not-deb = bara Sudomail från .deb-paketet kan installera uppdateringar
system-update-error-reaching-system = när systemet skulle nås
system-update-error-not-in-source = Sudomail { $version } finns inte i paketkällan än. Försök igen om några minuter
system-update-error-not-installed = systemet installerade inte Sudomail { $version }
system-update-error-no-packagekit = PackageKit är inte tillgängligt ({ $error }). Uppdatera Sudomail via Programuppdateraren
system-update-error-asking-packagekit = vid frågan till PackageKit
system-update-error-listening-packagekit = vid lyssning på PackageKit
system-update-error-asking-packagekit-to = när PackageKit ombads att { $method }
system-update-error-reading-packagekit = vid läsning från PackageKit
system-update-error-unfinished = systemet slutförde inte uppdateringen
system-update-error-packagekit-stopped = PackageKit stannade innan uppdateringen var klar
system-update-error-reaching-packagekit = när PackageKit skulle nås

# A mailto: link opened from another app.
system-mailto-invalid = E-postlänken är inte giltig.
system-mailto-busy = Avsluta eller stäng meddelandet du skriver och öppna sedan länken igen.

# The buttons of a new mail's notification, and what is said when one could not be done.
system-notification-open = Öppna
system-notification-archive = Arkivera
system-notification-mark-read = Markera som läst
system-notification-trash = Radera
system-notification-mark-read-failed = Det gick inte att markera meddelandet som läst.
system-notification-archive-failed = Det gick inte att arkivera meddelandet.
system-notification-trash-failed = Det gick inte att radera meddelandet.

# Quitting when the unsent mail cannot be saved, because the key it is locked with cannot be read.
system-quit-would-lose =
    { $os ->
        [macos] Sudomail kan inte spara din oskickade e-post: appen kan inte läsa nyckeln i nyckelringen. Avsluta igen för att avsluta och förlora den.
        [windows] Sudomail kan inte spara din oskickade e-post: appen kan inte läsa nyckeln i Autentiseringshanteraren. Avsluta igen för att avsluta och förlora den.
       *[linux] Sudomail kan inte spara din oskickade e-post: appen kan inte läsa nyckeln i nyckelringen. Avsluta igen för att avsluta och förlora den.
    }

# Settings › General › Open at login: why it could not be turned on or off.
system-login-item-needs-app = Öppna vid inloggning fungerar från Sudomail.app.
system-login-item-needs-macos-13 = Öppna vid inloggning kräver macOS 13 eller senare.
system-login-item-unavailable = Öppna vid inloggning är inte tillgängligt.
system-login-item-refused-macos = macOS tillät inte att Sudomail öppnas vid inloggning. Kontrollera Systeminställningar › Allmänt › Inloggningsobjekt.
system-login-item-off-failed = Det gick inte att stänga av öppning vid inloggning.
system-login-item-macos-only = Öppna vid inloggning finns bara på macOS just nu.
# Linux.
system-login-item-no-settings-folder = Det gick inte att hitta din inställningsmapp.
system-login-item-no-program = Det gick inte att hitta Sudomails programfil.
system-login-item-save-failed = Det gick inte att spara inloggningsobjektet.
system-login-item-no-desktop = Det gick inte att nå skrivbordets tjänster.
# Linux, inside Flatpak: the reason the desktop shows when it asks whether Sudomail may open at login.
system-login-item-reason = Hämta ny e-post när du loggar in.
system-login-item-refused-desktop = Skrivbordet tillät inte att Sudomail öppnas vid inloggning.
system-login-item-choice-failed = Det gick inte att spara valet.

# Linux: making Sudomail the app for email links.
system-mail-app-flatpak = Välj Sudomail för e-post i systemets Inställningar › Standardprogram.
system-mail-app-not-installed = Sudomail är inte installerat för det här skrivbordet.
system-mail-app-failed = Det gick inte att göra Sudomail till standardapp för e-post.

# Windows: what the taskbar button's badge says to a screen reader; $n is the unread count.
system-taskbar-unread = { $n } olästa

# Sudomail › About Sudomail: the paragraph under the version, and the links after it.
system-about-credits = © 2026 Luan Gjokaj. Sudomail är fri programvara under MIT-licensen, UTAN NÅGRA SOM HELST GARANTIER. Källkoden finns via länken nedan. Den bygger på GPUI och andra bibliotek med öppen källkod, vart och ett under sin egen licens.
system-about-source-code = Källkod
system-about-license = Licens
system-about-changelog = Ändringslogg

# A mailbox that took more than a minute to load.
system-checking-too-slow = E-postservern tog för lång tid på sig att svara. Läs in igen för att försöka på nytt.
