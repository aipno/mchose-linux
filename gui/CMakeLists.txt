cmake_minimum_required(VERSION 3.21)
project(mchose-gui VERSION 0.1.0 LANGUAGES CXX)

set(CMAKE_CXX_STANDARD 17)
set(CMAKE_CXX_STANDARD_REQUIRED ON)
set(CMAKE_AUTOMOC ON)

find_package(Qt6 REQUIRED COMPONENTS Quick QuickControls2)

qt_add_executable(mchose-gui
    main.cpp
    backend.cpp
    backend.h
)

qt_add_resources(mchose-gui "qml"
    PREFIX "/"
    FILES Main.qml
)

target_link_libraries(mchose-gui PRIVATE Qt6::Quick Qt6::QuickControls2)

install(TARGETS mchose-gui RUNTIME DESTINATION bin)
