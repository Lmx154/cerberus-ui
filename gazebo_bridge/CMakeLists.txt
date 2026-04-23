cmake_minimum_required(VERSION 3.16)

project(cerberus_gazebo_bridge VERSION 0.1.0 LANGUAGES CXX)

set(CMAKE_CXX_STANDARD 17)
set(CMAKE_CXX_STANDARD_REQUIRED ON)
set(CMAKE_CXX_EXTENSIONS OFF)

find_package(Threads REQUIRED)

add_executable(cerberus_gazebo_bridge
    src/bridge.cpp
    src/tcp_server.cpp
)

target_include_directories(cerberus_gazebo_bridge
    PRIVATE
        include
        src
)

target_link_libraries(cerberus_gazebo_bridge
    PRIVATE
        Threads::Threads
)
