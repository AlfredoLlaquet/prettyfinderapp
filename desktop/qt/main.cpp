// SPDX-License-Identifier: GPL-3.0-or-later
#include "application.h"
#include "mainwindow.h"

#include <QApplication>
#include <QCommandLineParser>
#include <QFile>
#include <QLineEdit>
#include <QSettings>
#include <QTemporaryDir>
#include <QTextBrowser>
#include <QTimer>
#include <QTreeWidget>
#include <cstdio>

int main(int argc, char **argv)
{
    QApplication app(argc, argv);
    const bool testing = app.arguments().contains(QStringLiteral("--smoke-test"));
    QTemporaryDir scratch;
    if (testing) {
        if (!scratch.isValid()) return 2;
        QSettings::setDefaultFormat(QSettings::IniFormat);
        QSettings::setPath(QSettings::IniFormat, QSettings::UserScope, scratch.path());
    }
    pf::initializeApplication(app);
    QCommandLineParser parser;
    parser.setApplicationDescription(QApplication::applicationDisplayName());
    parser.addHelpOption();
    parser.addVersionOption();
    parser.addOption({"smoke-test", QStringLiteral("Check that Pretty Finder™ can search for and preview a sample passage.")});
    parser.addPositionalArgument(QStringLiteral("folder"), QStringLiteral("Folder to search."), QStringLiteral("[folder]"));
    parser.process(app);
    pf::MainWindow window;
    if (!parser.positionalArguments().isEmpty())
        window.setFolder(parser.positionalArguments().constFirst());
    window.show();
    if (testing) {
        QFile sample(scratch.filePath(QStringLiteral("sample.txt")));
        if (!sample.open(QIODevice::WriteOnly) || sample.write("first line\nprettyfinder-package-check\n") < 0) return 2;
        sample.close();
        window.setFolder(scratch.path());
        window.findChild<QLineEdit *>("queryEdit")->setText(QStringLiteral("prettyfinder-package-check"));
        QTimer::singleShot(0, &window, &pf::MainWindow::startSearch);
        auto *poll = new QTimer(&window);
        QObject::connect(poll, &QTimer::timeout, &window, [&app, &window] {
            const auto *view = window.findChild<QTreeWidget *>("resultsView");
            const auto *preview = window.findChild<QTextBrowser *>("previewText");
            if (window.isVisible() && view->topLevelItemCount() == 1 && !preview->extraSelections().isEmpty()
                && preview->extraSelections().first().cursor.selectedText() == QStringLiteral("prettyfinder-package-check")) {
                std::puts("Pretty Finder™ found and highlighted the sample passage.");
                app.exit(0);
            }
        });
        poll->start(40);
        QTimer::singleShot(30000, &app, [&app] {
            std::fputs("Pretty Finder™ did not display the sample passage within 30 seconds.\n", stderr);
            app.exit(3);
        });
    }
    return app.exec();
}
