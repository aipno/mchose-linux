cmake_minimum_required(VERSION 3.21)
project(mchose-gui VERSION 0.1.0 LANGUAGES CXX)

set(CMAKE_CXX_STANDARD 17)
set(CMAKE_CXX_STANDARD_REQUIRED ON)
set(CMAKE_AUTOMOC ON)

find_package(Qt6 6.5 REQUIRED COMPONENTS Quick QuickControls2)

# Use the standard qrc:/qt/qml/<URI>/ resource prefix for QML modules.
qt_policy(SET QTP0001 NEW)

qt_add_executable(mchose-gui
    main.cpp
    backend.cpp
    backend.h
)

set(MCHOSE_QML_FILES
    Main.qml
    Theme.qml
    AppBackground.qml
    AppButton.qml
    GlassCard.qml
    MSelect.qml
    MSlider.qml
    MSwitch.qml
    Segmented.qml
    NumberField.qml
    SearchField.qml
    ColorField.qml
    DeviceGlyph.qml
    NavButton.qml
    DeviceSummaryCard.qml
    Sidebar.qml
    StatCard.qml
    QuickTile.qml
    PageScrollView.qml
    SettingLabel.qml
    InfoRow.qml
    OverviewPage.qml
    DpiPage.qml
    PerformancePage.qml
    ProfilesPage.qml
    LightingPage.qml
    KeysPage.qml
    RgbPage.qml
    AudioPage.qml
    DevicePage.qml
)

set_source_files_properties(Theme.qml PROPERTIES QT_QML_SINGLETON_TYPE TRUE)

file(GLOB MCHOSE_ICONS RELATIVE "${CMAKE_CURRENT_SOURCE_DIR}"
     "${CMAKE_CURRENT_SOURCE_DIR}/icons/*.svg")

qt_add_qml_module(mchose-gui
    URI MchoseGui
    VERSION 1.0
    QML_FILES ${MCHOSE_QML_FILES}
    RESOURCES ${MCHOSE_ICONS}
)

target_link_libraries(mchose-gui PRIVATE Qt6::Quick Qt6::QuickControls2)

install(TARGETS mchose-gui RUNTIME DESTINATION bin)
