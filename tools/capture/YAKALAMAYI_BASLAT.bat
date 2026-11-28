@echo off
rem Attack Shark R1 packet capture: opens the marker window.
rem Before running: copy the vendor app to capture\app and drop tools\hid_proxy\hid.dll next to it.
cd /d "%~dp0"
start "" pythonw "%~dp0isaretci.py"
