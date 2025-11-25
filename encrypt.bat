@echo off
chcp 65001 >nul
setlocal EnableDelayedExpansion

echo ========================================
echo Block Story Character File Encryptor
echo ========================================
echo.

REM Check if file was dragged
if "%~1"=="" (
    echo ERROR: No file specified!
    echo.
    echo Usage: Drag and drop a .json file onto this batch file
    echo.
    pause
    exit /b 1
)

REM Get the input file
set "INPUT_FILE=%~1"

REM Check if file exists
if not exist "!INPUT_FILE!" (
    echo ERROR: File not found - !INPUT_FILE!
    echo.
    pause
    exit /b 1
)

echo Input file: %~nx1
echo.

REM Check if Python is installed
python --version >nul 2>&1
if errorlevel 1 (
    echo ERROR: Python is not installed or not in PATH
    echo Please install Python from https://www.python.org/
    echo.
    pause
    exit /b 1
)

REM Check if pycryptodome is installed
python -c "import Crypto" >nul 2>&1
if errorlevel 1 (
    echo Installing required library: pycryptodome
    echo.
    pip install pycryptodome
    echo.
)

REM Run the encryption
echo Encrypting...
echo.
python "%~dp0crypto_tool.py" encrypt "!INPUT_FILE!"

if errorlevel 1 (
    echo.
    echo ========================================
    echo FAILED: Encryption failed!
    echo ========================================
) else (
    echo.
    echo ========================================
    echo SUCCESS: File encrypted successfully!
    echo ========================================
)

echo.
pause
