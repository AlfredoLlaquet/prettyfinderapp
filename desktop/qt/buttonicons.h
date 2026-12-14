// SPDX-License-Identifier: GPL-3.0-or-later
#pragma once

class QAbstractButton;

namespace pf {
enum class ButtonIcon {
    Browse, Search, Cancel, Pause, Resume, Options, Details, OpenOriginal,
    NextDocument, NextMatch, PreviousMatch, PreviousDocument
};
void setButtonIcon(QAbstractButton *button, ButtonIcon icon);
}
