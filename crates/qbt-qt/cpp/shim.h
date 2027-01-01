#pragma once
#include <QtCore/QString>
#include "rust/cxx.h"

// Save the first Qt Quick window to `path` (PNG). Used by the headless screenshot test hook.
bool qbt_grab_window(const QString& path);

// Install `qbremote_<locale>.qm` if one is found in `extra_dir`, `<exe dir>/translations` or the
// user's data directory. Returns whether a translator was installed (English is the fallback).
bool qbt_install_translator(const QString& extra_dir);

// Attach a fatal-mode QAbstractItemModelTester to every item model reachable from the Qt Quick
// windows. Returns how many testers were attached (models already tested are skipped).
int qbt_attach_model_testers();

// The application object is a QApplication (not a QGuiApplication): Qt.labs.platform's SystemTrayIcon
// is widgets-based and aborts ("Cannot create a QWidget without QApplication") without one.
void qbt_app_create(const rust::Vec<rust::String>& args);
void qbt_app_set_names(const QString& application, const QString& organization);
int qbt_app_exec();
void qbt_app_destroy(); // after the QML engine is gone
// True when the application object is a QApplication (needed by the widgets-based tray icon).
bool qbt_app_is_widgets();
