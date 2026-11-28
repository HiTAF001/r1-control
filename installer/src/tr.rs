//! Installer texts, one entry per language in `lang::LANGS` order. `{}` = placeholder.

pub struct S {
    pub title: &'static str, pub tagline: &'static str,
    pub h_install: &'static str, pub h_update: &'static str, pub h_remove: &'static str,
    pub no_admin: &'static str, pub desktop: &'static str, pub launch: &'static str, pub start_note: &'static str,
    pub remove_note: &'static str, pub installing: &'static str, pub removing: &'static str,
    pub ok_install: &'static str, pub ok_remove: &'static str, pub sub_install: &'static str, pub sub_remove: &'static str,
    pub failed: &'static str,
    pub b_install: &'static str, pub b_update: &'static str, pub b_remove: &'static str, pub b_cancel: &'static str,
    pub b_open: &'static str, pub b_close: &'static str, pub b_retry: &'static str,
}

pub fn t() -> &'static S { TABLE[crate::lang::current()] }

pub static TABLE: [&S; 17] = [&EN, &TR, &DE, &FR, &ES, &PT, &IT, &PL, &FI, &RU, &UK, &VI, &ID, &JA, &KO, &ZH, &AR];

const EN: S = S {
    title: "R1 Control setup", tagline: "Attack Shark R1 settings app · version {}",
    h_install: "Installation", h_update: "Update", h_remove: "Uninstall",
    no_admin: "No administrator rights needed. Install location:", desktop: "Add a desktop shortcut",
    launch: "Open the app after installation", start_note: "A Start menu shortcut and an entry in the Windows \"Apps\" list are added.",
    remove_note: "The app, its shortcuts and its uninstall entry will be removed. Settings stored in the mouse are not changed.",
    installing: "Installing…", removing: "Removing…",
    ok_install: "✔  Installation complete", ok_remove: "✔  Removed",
    sub_install: "You can open R1 Control from the Start menu.", sub_remove: "R1 Control has been removed from this computer.",
    failed: "✖  Something went wrong",
    b_install: "Install", b_update: "Update", b_remove: "Uninstall", b_cancel: "Cancel", b_open: "Open", b_close: "Close", b_retry: "Try again",
};

const TR: S = S {
    title: "R1 Control kurulumu", tagline: "Attack Shark R1 ayar uygulaması · sürüm {}",
    h_install: "Kurulum", h_update: "Güncelleme", h_remove: "Kaldırma",
    no_admin: "Yönetici izni gerekmez. Kurulacağı yer:", desktop: "Masaüstüne kısayol ekle",
    launch: "Kurulumdan sonra uygulamayı aç", start_note: "Başlat menüsüne kısayol ve Windows'un \"Uygulamalar\" listesine kaldırma kaydı eklenir.",
    remove_note: "Uygulama, kısayollar ve kaldırma kaydı silinecek. Farenin içindeki ayarlar değişmez.",
    installing: "Kuruluyor…", removing: "Kaldırılıyor…",
    ok_install: "✔  Kurulum tamamlandı", ok_remove: "✔  Kaldırıldı",
    sub_install: "R1 Control'ü Başlat menüsünden açabilirsiniz.", sub_remove: "R1 Control bilgisayardan silindi.",
    failed: "✖  Olmadı",
    b_install: "Kur", b_update: "Güncelle", b_remove: "Kaldır", b_cancel: "Vazgeç", b_open: "Aç", b_close: "Kapat", b_retry: "Tekrar dene",
};

const DE: S = S {
    title: "R1 Control einrichten", tagline: "Einstellungs-App für die Attack Shark R1 · Version {}",
    h_install: "Installation", h_update: "Aktualisierung", h_remove: "Deinstallation",
    no_admin: "Keine Administratorrechte nötig. Installationsort:", desktop: "Desktopverknüpfung erstellen",
    launch: "App nach der Installation öffnen", start_note: "Eine Startmenü-Verknüpfung und ein Eintrag in der Windows-Liste \"Apps\" werden angelegt.",
    remove_note: "App, Verknüpfungen und Deinstallationseintrag werden entfernt. Die in der Maus gespeicherten Einstellungen bleiben erhalten.",
    installing: "Wird installiert…", removing: "Wird entfernt…",
    ok_install: "✔  Installation abgeschlossen", ok_remove: "✔  Entfernt",
    sub_install: "R1 Control lässt sich über das Startmenü öffnen.", sub_remove: "R1 Control wurde von diesem Computer entfernt.",
    failed: "✖  Fehlgeschlagen",
    b_install: "Installieren", b_update: "Aktualisieren", b_remove: "Deinstallieren", b_cancel: "Abbrechen", b_open: "Öffnen", b_close: "Schließen", b_retry: "Erneut versuchen",
};

const FR: S = S {
    title: "Installation de R1 Control", tagline: "Application de réglage de l'Attack Shark R1 · version {}",
    h_install: "Installation", h_update: "Mise à jour", h_remove: "Désinstallation",
    no_admin: "Aucun droit administrateur requis. Emplacement :", desktop: "Ajouter un raccourci sur le bureau",
    launch: "Ouvrir l'application après l'installation", start_note: "Un raccourci dans le menu Démarrer et une entrée dans la liste « Applications » de Windows sont ajoutés.",
    remove_note: "L'application, ses raccourcis et son entrée de désinstallation seront supprimés. Les réglages enregistrés dans la souris ne changent pas.",
    installing: "Installation…", removing: "Suppression…",
    ok_install: "✔  Installation terminée", ok_remove: "✔  Supprimé",
    sub_install: "Vous pouvez ouvrir R1 Control depuis le menu Démarrer.", sub_remove: "R1 Control a été supprimé de cet ordinateur.",
    failed: "✖  Échec",
    b_install: "Installer", b_update: "Mettre à jour", b_remove: "Désinstaller", b_cancel: "Annuler", b_open: "Ouvrir", b_close: "Fermer", b_retry: "Réessayer",
};

const ES: S = S {
    title: "Instalación de R1 Control", tagline: "Aplicación de ajustes del Attack Shark R1 · versión {}",
    h_install: "Instalación", h_update: "Actualización", h_remove: "Desinstalación",
    no_admin: "No se necesitan permisos de administrador. Ubicación:", desktop: "Crear acceso directo en el escritorio",
    launch: "Abrir la aplicación al terminar", start_note: "Se añaden un acceso directo en el menú Inicio y una entrada en la lista \"Aplicaciones\" de Windows.",
    remove_note: "Se eliminarán la aplicación, sus accesos directos y su entrada de desinstalación. Los ajustes guardados en el ratón no cambian.",
    installing: "Instalando…", removing: "Eliminando…",
    ok_install: "✔  Instalación completada", ok_remove: "✔  Eliminado",
    sub_install: "Puedes abrir R1 Control desde el menú Inicio.", sub_remove: "R1 Control se eliminó de este equipo.",
    failed: "✖  Algo salió mal",
    b_install: "Instalar", b_update: "Actualizar", b_remove: "Desinstalar", b_cancel: "Cancelar", b_open: "Abrir", b_close: "Cerrar", b_retry: "Reintentar",
};

const PT: S = S {
    title: "Instalação do R1 Control", tagline: "App de configuração do Attack Shark R1 · versão {}",
    h_install: "Instalação", h_update: "Atualização", h_remove: "Desinstalação",
    no_admin: "Não precisa de permissão de administrador. Local:", desktop: "Criar atalho na área de trabalho",
    launch: "Abrir o app após a instalação", start_note: "São adicionados um atalho no menu Iniciar e uma entrada na lista \"Aplicativos\" do Windows.",
    remove_note: "O app, os atalhos e a entrada de desinstalação serão removidos. As configurações salvas no mouse não mudam.",
    installing: "Instalando…", removing: "Removendo…",
    ok_install: "✔  Instalação concluída", ok_remove: "✔  Removido",
    sub_install: "Você pode abrir o R1 Control pelo menu Iniciar.", sub_remove: "O R1 Control foi removido deste computador.",
    failed: "✖  Algo deu errado",
    b_install: "Instalar", b_update: "Atualizar", b_remove: "Desinstalar", b_cancel: "Cancelar", b_open: "Abrir", b_close: "Fechar", b_retry: "Tentar de novo",
};

const IT: S = S {
    title: "Installazione di R1 Control", tagline: "App di configurazione per Attack Shark R1 · versione {}",
    h_install: "Installazione", h_update: "Aggiornamento", h_remove: "Disinstallazione",
    no_admin: "Non servono permessi di amministratore. Percorso:", desktop: "Aggiungi un collegamento sul desktop",
    launch: "Apri l'app al termine", start_note: "Vengono aggiunti un collegamento nel menu Start e una voce nell'elenco \"App\" di Windows.",
    remove_note: "L'app, i collegamenti e la voce di disinstallazione verranno rimossi. Le impostazioni salvate nel mouse non cambiano.",
    installing: "Installazione…", removing: "Rimozione…",
    ok_install: "✔  Installazione completata", ok_remove: "✔  Rimosso",
    sub_install: "Puoi aprire R1 Control dal menu Start.", sub_remove: "R1 Control è stato rimosso da questo computer.",
    failed: "✖  Qualcosa è andato storto",
    b_install: "Installa", b_update: "Aggiorna", b_remove: "Disinstalla", b_cancel: "Annulla", b_open: "Apri", b_close: "Chiudi", b_retry: "Riprova",
};

const PL: S = S {
    title: "Instalacja R1 Control", tagline: "Aplikacja ustawień Attack Shark R1 · wersja {}",
    h_install: "Instalacja", h_update: "Aktualizacja", h_remove: "Odinstalowanie",
    no_admin: "Uprawnienia administratora nie są potrzebne. Lokalizacja:", desktop: "Dodaj skrót na pulpicie",
    launch: "Otwórz aplikację po instalacji", start_note: "Dodawany jest skrót w menu Start i wpis na liście \"Aplikacje\" systemu Windows.",
    remove_note: "Aplikacja, skróty i wpis odinstalowania zostaną usunięte. Ustawienia zapisane w myszy się nie zmienią.",
    installing: "Instalowanie…", removing: "Usuwanie…",
    ok_install: "✔  Instalacja zakończona", ok_remove: "✔  Usunięto",
    sub_install: "R1 Control można otworzyć z menu Start.", sub_remove: "R1 Control został usunięty z tego komputera.",
    failed: "✖  Coś poszło nie tak",
    b_install: "Zainstaluj", b_update: "Aktualizuj", b_remove: "Odinstaluj", b_cancel: "Anuluj", b_open: "Otwórz", b_close: "Zamknij", b_retry: "Spróbuj ponownie",
};

const FI: S = S {
    title: "R1 Control -asennus", tagline: "Attack Shark R1 -asetussovellus · versio {}",
    h_install: "Asennus", h_update: "Päivitys", h_remove: "Asennuksen poisto",
    no_admin: "Järjestelmänvalvojan oikeuksia ei tarvita. Sijainti:", desktop: "Lisää pikakuvake työpöydälle",
    launch: "Avaa sovellus asennuksen jälkeen", start_note: "Käynnistä-valikkoon lisätään pikakuvake ja Windowsin \"Sovellukset\"-luetteloon merkintä.",
    remove_note: "Sovellus, pikakuvakkeet ja poistomerkintä poistetaan. Hiireen tallennetut asetukset eivät muutu.",
    installing: "Asennetaan…", removing: "Poistetaan…",
    ok_install: "✔  Asennus valmis", ok_remove: "✔  Poistettu",
    sub_install: "R1 Controlin voi avata Käynnistä-valikosta.", sub_remove: "R1 Control on poistettu tästä tietokoneesta.",
    failed: "✖  Jokin meni vikaan",
    b_install: "Asenna", b_update: "Päivitä", b_remove: "Poista", b_cancel: "Peruuta", b_open: "Avaa", b_close: "Sulje", b_retry: "Yritä uudelleen",
};

const RU: S = S {
    title: "Установка R1 Control", tagline: "Приложение настройки Attack Shark R1 · версия {}",
    h_install: "Установка", h_update: "Обновление", h_remove: "Удаление",
    no_admin: "Права администратора не нужны. Папка установки:", desktop: "Создать ярлык на рабочем столе",
    launch: "Открыть приложение после установки", start_note: "Добавляются ярлык в меню «Пуск» и запись в списке «Приложения» Windows.",
    remove_note: "Приложение, ярлыки и запись удаления будут удалены. Настройки, сохранённые в мыши, не изменятся.",
    installing: "Установка…", removing: "Удаление…",
    ok_install: "✔  Установка завершена", ok_remove: "✔  Удалено",
    sub_install: "R1 Control можно открыть из меню «Пуск».", sub_remove: "R1 Control удалён с этого компьютера.",
    failed: "✖  Что-то пошло не так",
    b_install: "Установить", b_update: "Обновить", b_remove: "Удалить", b_cancel: "Отмена", b_open: "Открыть", b_close: "Закрыть", b_retry: "Повторить",
};

const UK: S = S {
    title: "Встановлення R1 Control", tagline: "Застосунок налаштування Attack Shark R1 · версія {}",
    h_install: "Встановлення", h_update: "Оновлення", h_remove: "Видалення",
    no_admin: "Права адміністратора не потрібні. Тека встановлення:", desktop: "Створити ярлик на робочому столі",
    launch: "Відкрити застосунок після встановлення", start_note: "Додаються ярлик у меню «Пуск» і запис у списку «Застосунки» Windows.",
    remove_note: "Застосунок, ярлики та запис видалення буде видалено. Налаштування, збережені в миші, не зміняться.",
    installing: "Встановлення…", removing: "Видалення…",
    ok_install: "✔  Встановлення завершено", ok_remove: "✔  Видалено",
    sub_install: "R1 Control можна відкрити з меню «Пуск».", sub_remove: "R1 Control видалено з цього комп'ютера.",
    failed: "✖  Щось пішло не так",
    b_install: "Встановити", b_update: "Оновити", b_remove: "Видалити", b_cancel: "Скасувати", b_open: "Відкрити", b_close: "Закрити", b_retry: "Повторити",
};

const VI: S = S {
    title: "Cài đặt R1 Control", tagline: "Ứng dụng cài đặt cho Attack Shark R1 · phiên bản {}",
    h_install: "Cài đặt", h_update: "Cập nhật", h_remove: "Gỡ cài đặt",
    no_admin: "Không cần quyền quản trị. Vị trí cài đặt:", desktop: "Thêm lối tắt trên màn hình",
    launch: "Mở ứng dụng sau khi cài đặt", start_note: "Một lối tắt trong menu Start và một mục trong danh sách \"Ứng dụng\" của Windows sẽ được thêm.",
    remove_note: "Ứng dụng, các lối tắt và mục gỡ cài đặt sẽ bị xóa. Cài đặt lưu trong chuột không thay đổi.",
    installing: "Đang cài đặt…", removing: "Đang gỡ…",
    ok_install: "✔  Cài đặt hoàn tất", ok_remove: "✔  Đã gỡ",
    sub_install: "Bạn có thể mở R1 Control từ menu Start.", sub_remove: "R1 Control đã được gỡ khỏi máy tính này.",
    failed: "✖  Đã xảy ra lỗi",
    b_install: "Cài đặt", b_update: "Cập nhật", b_remove: "Gỡ cài đặt", b_cancel: "Hủy", b_open: "Mở", b_close: "Đóng", b_retry: "Thử lại",
};

const ID: S = S {
    title: "Instalasi R1 Control", tagline: "Aplikasi pengaturan Attack Shark R1 · versi {}",
    h_install: "Instalasi", h_update: "Pembaruan", h_remove: "Copot pemasangan",
    no_admin: "Tidak perlu hak administrator. Lokasi instalasi:", desktop: "Tambahkan pintasan di desktop",
    launch: "Buka aplikasi setelah instalasi", start_note: "Pintasan di menu Start dan entri di daftar \"Aplikasi\" Windows akan ditambahkan.",
    remove_note: "Aplikasi, pintasan, dan entri pencopotannya akan dihapus. Pengaturan yang tersimpan di mouse tidak berubah.",
    installing: "Menginstal…", removing: "Menghapus…",
    ok_install: "✔  Instalasi selesai", ok_remove: "✔  Dihapus",
    sub_install: "Anda dapat membuka R1 Control dari menu Start.", sub_remove: "R1 Control telah dihapus dari komputer ini.",
    failed: "✖  Terjadi kesalahan",
    b_install: "Instal", b_update: "Perbarui", b_remove: "Copot", b_cancel: "Batal", b_open: "Buka", b_close: "Tutup", b_retry: "Coba lagi",
};

const JA: S = S {
    title: "R1 Control セットアップ", tagline: "Attack Shark R1 設定アプリ · バージョン {}",
    h_install: "インストール", h_update: "アップデート", h_remove: "アンインストール",
    no_admin: "管理者権限は不要です。インストール先:", desktop: "デスクトップにショートカットを作成",
    launch: "インストール後にアプリを開く", start_note: "スタートメニューのショートカットと、Windows の「アプリ」一覧への登録が追加されます。",
    remove_note: "アプリ、ショートカット、アンインストール情報が削除されます。マウスに保存された設定は変わりません。",
    installing: "インストール中…", removing: "削除中…",
    ok_install: "✔  インストールが完了しました", ok_remove: "✔  削除しました",
    sub_install: "R1 Control はスタートメニューから開けます。", sub_remove: "R1 Control をこのコンピューターから削除しました。",
    failed: "✖  失敗しました",
    b_install: "インストール", b_update: "アップデート", b_remove: "アンインストール", b_cancel: "キャンセル", b_open: "開く", b_close: "閉じる", b_retry: "再試行",
};

const KO: S = S {
    title: "R1 Control 설치", tagline: "Attack Shark R1 설정 앱 · 버전 {}",
    h_install: "설치", h_update: "업데이트", h_remove: "제거",
    no_admin: "관리자 권한이 필요 없습니다. 설치 위치:", desktop: "바탕 화면에 바로 가기 만들기",
    launch: "설치 후 앱 열기", start_note: "시작 메뉴 바로 가기와 Windows \"앱\" 목록 항목이 추가됩니다.",
    remove_note: "앱, 바로 가기, 제거 항목이 삭제됩니다. 마우스에 저장된 설정은 바뀌지 않습니다.",
    installing: "설치 중…", removing: "제거 중…",
    ok_install: "✔  설치 완료", ok_remove: "✔  제거됨",
    sub_install: "시작 메뉴에서 R1 Control을 열 수 있습니다.", sub_remove: "R1 Control이 이 컴퓨터에서 제거되었습니다.",
    failed: "✖  문제가 발생했습니다",
    b_install: "설치", b_update: "업데이트", b_remove: "제거", b_cancel: "취소", b_open: "열기", b_close: "닫기", b_retry: "다시 시도",
};

const ZH: S = S {
    title: "R1 Control 安装", tagline: "Attack Shark R1 设置应用 · 版本 {}",
    h_install: "安装", h_update: "更新", h_remove: "卸载",
    no_admin: "无需管理员权限。安装位置：", desktop: "创建桌面快捷方式",
    launch: "安装后打开应用", start_note: "将添加开始菜单快捷方式，并在 Windows“应用”列表中添加条目。",
    remove_note: "将删除应用、快捷方式和卸载条目。鼠标中保存的设置不会改变。",
    installing: "正在安装…", removing: "正在卸载…",
    ok_install: "✔  安装完成", ok_remove: "✔  已卸载",
    sub_install: "可以从开始菜单打开 R1 Control。", sub_remove: "R1 Control 已从此电脑中删除。",
    failed: "✖  出现问题",
    b_install: "安装", b_update: "更新", b_remove: "卸载", b_cancel: "取消", b_open: "打开", b_close: "关闭", b_retry: "重试",
};

const AR: S = S {
    title: "تثبيت R1 Control", tagline: "تطبيق إعدادات Attack Shark R1 · الإصدار {}",
    h_install: "التثبيت", h_update: "التحديث", h_remove: "إلغاء التثبيت",
    no_admin: "لا حاجة لصلاحيات المسؤول. مكان التثبيت:", desktop: "إضافة اختصار على سطح المكتب",
    launch: "فتح التطبيق بعد التثبيت", start_note: "يضاف اختصار في قائمة ابدأ وإدخال في قائمة التطبيقات في Windows.",
    remove_note: "سيتم حذف التطبيق واختصاراته وإدخال إلغاء التثبيت. لا تتغير الإعدادات المحفوظة في الفأرة.",
    installing: "جار التثبيت…", removing: "جار الحذف…",
    ok_install: "✔  اكتمل التثبيت", ok_remove: "✔  تم الحذف",
    sub_install: "يمكنك فتح R1 Control من قائمة ابدأ.", sub_remove: "تم حذف R1 Control من هذا الحاسوب.",
    failed: "✖  حدث خطأ",
    b_install: "تثبيت", b_update: "تحديث", b_remove: "إلغاء التثبيت", b_cancel: "إلغاء", b_open: "فتح", b_close: "إغلاق", b_retry: "إعادة المحاولة",
};
