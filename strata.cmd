@echo off
setlocal
node "%~dp0tools\strata.mjs" %*
exit /b %errorlevel%
