# Updates: what Settings and the update's card say while checking or installing, and after.
system-update-not-here = Эта сборка не обновляется сама.
system-update-not-here-notice = Эта сборка не обновляется сама. Чтобы получать обновления, загрузите Sudomail с sudomail.app.
system-update-checking = Проверка обновлений…
# Linux: while the system installs the newer version.
system-update-installing = Обновление…
# $version is the new version's number, as "1.4.0".
system-update-ready = Sudomail { $version } готова.
system-update-available = Доступна Sudomail { $version }.
system-update-current = У вас последняя версия Sudomail.
system-update-check-failed = Не удалось проверить обновления.
# $error is one of the system-update-error messages below, or the system's own words.
system-update-check-failed-notice = Не удалось проверить обновления: { $error }.
system-update-install-failed = Не удалось обновить.
system-update-install-failed-notice = Не удалось обновить Sudomail: { $error }.
# The update's card.
system-update-card-checking = Проверка обновлений…
system-update-card-current = Последняя версия
system-update-card-ready = Sudomail { $version } готова. Перезапустите для обновления.

# Why an update could not be checked or installed, after "Couldn’t check for updates: ".
system-update-error-bad-version = версия обновления указана неверно
system-update-error-not-ours = обновление не из выпусков Sudomail
system-update-error-no-checksum = у обновления нет действительной контрольной суммы
system-update-error-not-here = эта сборка не обновляется сама
system-update-error-not-bundle = приложение запущено не из Sudomail.app
system-update-error-asking = при запросе новой версии
system-update-error-reading = при чтении новой версии
system-update-error-no-folder = нет папки
system-update-error-folder = Sudomail не может обновиться в папке { $folder }
system-update-error-no-home = нет домашней папки
system-update-error-making-folder = при создании папки обновления
system-update-error-too-large = обновление слишком большое
system-update-error-damaged = обновление повреждено (контрольная сумма не совпадает)
system-update-error-not-signed = обновление не подписано Sudomail
system-update-error-not-notarized = обновление не нотаризовано
system-update-error-wrong-version = обновление не версии { $version }
system-update-error-quarantine = при снятии карантина с обновления
system-update-error-system-installs = эта система устанавливает обновления сама
system-update-error-downloading = при загрузке обновления
system-update-error-saving = при сохранении обновления
system-update-error-not-deb = устанавливать обновления может только Sudomail из пакета .deb
system-update-error-reaching-system = при обращении к системе
system-update-error-not-in-source = Sudomail { $version } ещё нет в источнике пакетов. Повторите через несколько минут
system-update-error-not-installed = система не установила Sudomail { $version }
system-update-error-no-packagekit = PackageKit недоступен ({ $error }). Обновите Sudomail через «Обновление приложений»
system-update-error-asking-packagekit = при запросе к PackageKit
system-update-error-listening-packagekit = при ожидании ответа PackageKit
system-update-error-asking-packagekit-to = при запросе к PackageKit на { $method }
system-update-error-reading-packagekit = при чтении ответа PackageKit
system-update-error-unfinished = система не завершила обновление
system-update-error-packagekit-stopped = PackageKit остановился до завершения обновления
system-update-error-reaching-packagekit = при обращении к PackageKit

# A mailto: link opened from another app.
system-mailto-invalid = Эта ссылка на адрес электронной почты недействительна.
system-mailto-busy = Допишите или закройте письмо, которое сейчас пишете, затем снова откройте ссылку.

# The buttons of a new mail's notification, and what is said when one could not be done.
system-notification-open = Открыть
system-notification-archive = Архивировать
system-notification-mark-read = Прочитано
system-notification-trash = Удалить
system-notification-mark-read-failed = Не удалось отметить письмо как прочитанное.
system-notification-archive-failed = Не удалось архивировать письмо.
system-notification-trash-failed = Не удалось удалить письмо.

# Quitting when the unsent mail cannot be saved, because the key it is locked with cannot be read.
system-quit-would-lose =
    { $os ->
        [macos] Sudomail не может сохранить неотправленную почту: не удаётся прочитать её ключ в связке ключей. Выйдите ещё раз, чтобы выйти и потерять её.
        [windows] Sudomail не может сохранить неотправленную почту: не удаётся прочитать её ключ в диспетчере учетных данных. Выйдите ещё раз, чтобы выйти и потерять её.
       *[linux] Sudomail не может сохранить неотправленную почту: не удаётся прочитать её ключ в связке ключей. Выйдите ещё раз, чтобы выйти и потерять её.
    }

# Settings › General › Open at login: why it could not be turned on or off.
system-login-item-needs-app = Открытие при входе работает из Sudomail.app.
system-login-item-needs-macos-13 = Для открытия при входе нужна macOS 13 или новее.
system-login-item-unavailable = Открытие при входе недоступно.
system-login-item-refused-macos = macOS не разрешила Sudomail открываться при входе. Проверьте «Системные настройки › Основные › Объекты входа».
system-login-item-off-failed = Не удалось отключить открытие при входе.
system-login-item-macos-only = Открытие при входе пока доступно только в macOS.
# Linux.
system-login-item-no-settings-folder = Не удалось найти папку настроек.
system-login-item-no-program = Не удалось найти файл программы Sudomail.
system-login-item-save-failed = Не удалось сохранить объект входа.
system-login-item-no-desktop = Не удалось связаться со службами рабочего стола.
# Linux, inside Flatpak: the reason the desktop shows when it asks whether Sudomail may open at login.
system-login-item-reason = Проверять новую почту при входе в систему.
system-login-item-refused-desktop = Рабочий стол не разрешил Sudomail открываться при входе.
system-login-item-choice-failed = Не удалось сохранить выбор.

# Linux: making Sudomail the app for email links.
system-mail-app-flatpak = Выберите Sudomail для почты в разделе «Настройки › Приложения по умолчанию» вашей системы.
system-mail-app-not-installed = Sudomail не установлена для этого рабочего стола.
system-mail-app-failed = Не удалось сделать Sudomail почтовым приложением по умолчанию.

# Windows: what the taskbar button's badge says to a screen reader; $n is the unread count.
system-taskbar-unread = Непрочитанных: { $n }

# Sudomail › About Sudomail: the paragraph under the version, and the links after it.
system-about-credits = © 2026 Luan Gjokaj. Sudomail является свободным ПО под лицензией MIT, БЕЗ КАКИХ-ЛИБО ГАРАНТИЙ. Исходный код доступен по ссылке ниже. Приложение построено на GPUI и других библиотеках с открытым исходным кодом, каждая под своей лицензией.
system-about-source-code = Исходный код
system-about-license = Лицензия
system-about-changelog = Список изменений

# A mailbox that took more than a minute to load.
system-checking-too-slow = Почтовый сервер слишком долго отвечал. Обновите, чтобы повторить.
