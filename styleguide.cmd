@echo off
rem Opens the UI style guide: builds it as one HTML file from the current components and opens it.
rem Needs Node.js. The first run installs the packages of web/ (a few minutes), later runs take seconds.
cd /d "%~dp0web" || exit /b 1
if not exist node_modules call npm ci || exit /b 1
call npm run styleguide:build || exit /b 1
start "" "%~dp0web\dist-styleguide\styleguide.html"
