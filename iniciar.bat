@echo off
rem Inicia el juego Tragamonedas. Se puede abrir con doble clic.

rem Ubicarse en la carpeta de este archivo.
cd /d "%~dp0"

rem Por si cargo no esta en el PATH de esta ventana.
set "PATH=%USERPROFILE%\.cargo\bin;%PATH%"

rem --release: version optimizada (la primera vez tarda en compilar).
cargo run --release -q
if errorlevel 1 (
    echo.
    echo Ocurrio un error al compilar o ejecutar el juego.
    pause
)
