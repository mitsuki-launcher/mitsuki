use cxx_qt::Threading;
use cxx_qt_lib::QString;
use mitsuki_core::desktop_session;
use std::pin::Pin;
use std::thread;

use crate::dbus::login1;

#[cxx_qt::bridge]
pub mod qobject {
    unsafe extern "C++" {
        include!("cxx-qt-lib/qstring.h");
        type QString = cxx_qt_lib::QString;
    }

    extern "RustQt" {
        #[qobject]
        #[qml_element]
        type PowerBridge = super::PowerRust;
    }

    unsafe extern "RustQt" {
        #[qinvokable]
        #[cxx_name = "canReboot"]
        fn can_reboot(self: &PowerBridge) -> bool;

        #[qinvokable]
        #[cxx_name = "canPowerOff"]
        fn can_power_off(self: &PowerBridge) -> bool;

        #[qinvokable]
        fn reboot(self: &PowerBridge) -> QString;

        #[qinvokable]
        #[cxx_name = "powerOff"]
        fn power_off(self: &PowerBridge) -> QString;

        #[qinvokable]
        #[cxx_name = "detectDesktopCommand"]
        fn detect_desktop_command(self: &PowerBridge) -> QString;

        #[qinvokable]
        #[cxx_name = "switchToDesktop"]
        fn switch_to_desktop(self: Pin<&mut PowerBridge>, command: &QString);

        #[qsignal]
        #[cxx_name = "desktopSwitched"]
        fn desktop_switched(self: Pin<&mut PowerBridge>);

        #[qsignal]
        #[cxx_name = "desktopSwitchFailed"]
        fn desktop_switch_failed(self: Pin<&mut PowerBridge>, error: &QString);
    }

    impl cxx_qt::Threading for PowerBridge {}
}

#[derive(Default)]
pub struct PowerRust;

fn error_text(result: Result<(), String>) -> QString {
    QString::from(&result.err().unwrap_or_default())
}

impl qobject::PowerBridge {
    fn can_reboot(&self) -> bool {
        login1::can_reboot()
    }

    fn can_power_off(&self) -> bool {
        login1::can_power_off()
    }

    fn reboot(&self) -> QString {
        error_text(login1::reboot())
    }

    fn power_off(&self) -> QString {
        error_text(login1::power_off())
    }

    fn detect_desktop_command(&self) -> QString {
        QString::from(desktop_session::detect_switch_command().unwrap_or_default())
    }

    fn switch_to_desktop(self: Pin<&mut Self>, command: &QString) {
        let command = command.to_string();
        let qt_thread = self.qt_thread();
        thread::spawn(move || {
            let result = desktop_session::run_switch_command(&command);
            let _ = qt_thread.queue(move |bridge: Pin<&mut qobject::PowerBridge>| match result {
                Ok(()) => bridge.desktop_switched(),
                Err(e) => {
                    tracing::error!("switch to desktop: {e:#}");
                    bridge.desktop_switch_failed(&QString::from(&format!("{e:#}")));
                }
            });
        });
    }
}
