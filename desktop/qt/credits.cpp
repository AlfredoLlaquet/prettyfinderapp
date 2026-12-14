// SPDX-License-Identifier: GPL-3.0-or-later
#include "credits.h"
#include "language.h"
#include <QApplication>
#include <QDialog>
#include <QDialogButtonBox>
#include <QDirIterator>
#include <QFile>
#include <QHBoxLayout>
#include <QIcon>
#include <QLabel>
#include <QListWidget>
#include <QPlainTextEdit>
#include <QPushButton>
#include <QScreen>
#include <QSplitter>
#include <QVBoxLayout>

static void registerLicenses()
{
    static const bool registered = [] { Q_INIT_RESOURCE(pretty_finder_licenses); return true; }();
    Q_UNUSED(registered);
}

namespace pf {
void showCredits(QWidget *parent, bool licenses)
{
    registerLicenses();
    QDialog dialog(parent);
    dialog.setWindowTitle(licenses ? ui("Licenses") : ui("About Pretty Finder™"));
    dialog.setObjectName(licenses ? "licensesDialog" : "aboutDialog");
    auto *layout = new QVBoxLayout(&dialog);
    if (licenses) {
        auto *split = new QSplitter(&dialog);
        auto *list = new QListWidget(split);
        auto *view = new QPlainTextEdit(split);
        list->setObjectName("licenseList");
        list->setAccessibleName(ui("License files"));
        view->setObjectName("licenseText");
        view->setAccessibleName(ui("License text"));
        view->setReadOnly(true);
        split->setStretchFactor(1, 1);
        layout->addWidget(split);
        const QDir executable(QCoreApplication::applicationDirPath());
        const QStringList roots{QStringLiteral(":/licenses"), executable.filePath("../share/doc/prettyfinder"),
                                executable.filePath("../Resources/licenses")};
        QMap<QString, QString> paths;
        for (const auto &root : roots) {
            QDirIterator it(root, QDir::Files, QDirIterator::Subdirectories);
            while (it.hasNext()) {
                const auto path = it.next();
                paths.insert(QDir(root).relativeFilePath(path), path);
            }
        }
        QStringList names = paths.keys();
        for (const auto &id : {"NOTICE.md", "LICENSE"}) {
            if (names.removeOne(QString::fromLatin1(id))) names.prepend(QString::fromLatin1(id));
        }
        for (const auto &name : names) {
            auto *item = new QListWidgetItem(name, list);
            item->setData(Qt::UserRole, paths[name]);
        }
        QObject::connect(list, &QListWidget::currentItemChanged, &dialog, [view](QListWidgetItem *item) {
            if (!item) return;
            QFile file(item->data(Qt::UserRole).toString());
            view->setPlainText(file.open(QIODevice::ReadOnly) ? QString::fromUtf8(file.readAll())
                                                               : ui("The license text could not be opened."));
        });
        list->setCurrentRow(0);
        dialog.resize(QSize(760, 480).boundedTo(dialog.screen()->availableGeometry().size() * 0.88));
    } else {
        dialog.setMinimumWidth(qMin(490, dialog.screen()->availableGeometry().width() * 9 / 10));
        layout->setContentsMargins(20, 16, 20, 16);
        layout->setSpacing(12);
        auto *header = new QHBoxLayout;
        auto *identity = new QVBoxLayout;
        auto *heading = new QLabel(QApplication::applicationDisplayName() + QLatin1Char(' ')
                                   + QCoreApplication::applicationVersion(), &dialog);
        QFont title = heading->font();
        title.setPointSizeF(heading->fontInfo().pointSizeF() * 1.4);
        title.setBold(true);
        heading->setFont(title);
        heading->setTextInteractionFlags(Qt::TextSelectableByMouse);
        identity->addWidget(heading);
        auto paragraph = [&dialog](const QString &text) {
            auto *label = new QLabel(text, &dialog);
            label->setWordWrap(true);
            label->setTextInteractionFlags(Qt::TextSelectableByMouse | Qt::TextSelectableByKeyboard);
            return label;
        };
        identity->addWidget(paragraph(ui("Search inside local documents.")));
        identity->addWidget(paragraph(ui("Created and directed by Alfredo Llaquet-Alsina.") + QLatin1Char('\n')
                                      + ui("Implemented by ChatGPT.")));
        header->addLayout(identity, 1);
        auto *logo = new QLabel(&dialog);
        logo->setObjectName("aboutLogo");
        logo->setAccessibleName(ui("Pretty Finder™ logo"));
        const QSize size(150, 150);
        logo->setPixmap(QIcon(QStringLiteral(":/art/RSC_PrettyFinder_logo.png")).pixmap(size, dialog.devicePixelRatioF()));
        logo->setAlignment(Qt::AlignCenter);
        logo->setFixedSize(size);
        header->addWidget(logo, 0, Qt::AlignTop);
        layout->addLayout(header);
        layout->addWidget(paragraph(ui("Pretty Finder™ succeeds Hello Needle, which grew out of Clapgrep by Leopold Luley and contributors.")));
        layout->addWidget(paragraph(ui("You may modify and redistribute Pretty Finder™ under the GNU General Public License, version 3 only. The program comes without a warranty.")));
    }
    auto *buttons = new QDialogButtonBox(&dialog);
    buttons->addButton(ui("Close"), QDialogButtonBox::RejectRole);
    if (!licenses) {
        auto *button = buttons->addButton(ui("Licenses"), QDialogButtonBox::ActionRole);
        QObject::connect(button, &QPushButton::clicked, &dialog, [&dialog]{ showCredits(&dialog, true); });
    }
    QObject::connect(buttons, &QDialogButtonBox::rejected, &dialog, &QDialog::reject);
    layout->addWidget(buttons);
    dialog.exec();
}
}
