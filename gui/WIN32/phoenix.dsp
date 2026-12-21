# Microsoft Developer Studio Project File - Name="phoenix" - Package Owner=<4>
# Microsoft Developer Studio Generated Build File, Format Version 6.00
# ** DO NOT EDIT **

# TARGTYPE "Win32 (x86) Application" 0x0101

CFG=phoenix - Win32 Debug
!MESSAGE This is not a valid makefile. To build this project using NMAKE,
!MESSAGE use the Export Makefile command and run
!MESSAGE 
!MESSAGE NMAKE /f "phoenix.mak".
!MESSAGE 
!MESSAGE You can specify a configuration when running NMAKE
!MESSAGE by defining the macro CFG on the command line. For example:
!MESSAGE 
!MESSAGE NMAKE /f "phoenix.mak" CFG="phoenix - Win32 Debug"
!MESSAGE 
!MESSAGE Possible choices for configuration are:
!MESSAGE 
!MESSAGE "phoenix - Win32 Release" (based on "Win32 (x86) Application")
!MESSAGE "phoenix - Win32 Debug" (based on "Win32 (x86) Application")
!MESSAGE 

# Begin Project
# PROP AllowPerConfigDependencies 0
# PROP Scc_ProjName ""
# PROP Scc_LocalPath ""
CPP=cl.exe
MTL=midl.exe
RSC=rc.exe

!IF  "$(CFG)" == "phoenix - Win32 Release"

# PROP BASE Use_MFC 0
# PROP BASE Use_Debug_Libraries 0
# PROP BASE Output_Dir "Release"
# PROP BASE Intermediate_Dir "Release"
# PROP BASE Target_Dir ""
# PROP Use_MFC 0
# PROP Use_Debug_Libraries 0
# PROP Output_Dir "Release"
# PROP Intermediate_Dir "Release"
# PROP Ignore_Export_Lib 0
# PROP Target_Dir ""
# ADD BASE CPP /nologo /W3 /GX /O2 /D "WIN32" /D "NDEBUG" /D "_WINDOWS" /D "_MBCS" /YX /FD /c
# ADD CPP /nologo /W3 /GX /O2 /D "WIN32" /D "NDEBUG" /D "_WINDOWS" /D "_MBCS" /YX /FD /c
# ADD BASE MTL /nologo /D "NDEBUG" /mktyplib203 /win32
# ADD MTL /nologo /D "NDEBUG" /mktyplib203 /win32
# ADD BASE RSC /l 0x409 /d "NDEBUG"
# ADD RSC /l 0x409 /d "NDEBUG"
BSC32=bscmake.exe
# ADD BASE BSC32 /nologo
# ADD BSC32 /nologo
LINK32=link.exe
# ADD BASE LINK32 kernel32.lib user32.lib gdi32.lib winspool.lib comdlg32.lib advapi32.lib shell32.lib ole32.lib oleaut32.lib uuid.lib odbc32.lib odbccp32.lib /nologo /subsystem:windows /machine:I386
# ADD LINK32 kernel32.lib user32.lib gdi32.lib winspool.lib comdlg32.lib advapi32.lib shell32.lib ole32.lib oleaut32.lib uuid.lib odbc32.lib odbccp32.lib /nologo /subsystem:windows /machine:I386

!ELSEIF  "$(CFG)" == "phoenix - Win32 Debug"

# PROP BASE Use_MFC 0
# PROP BASE Use_Debug_Libraries 1
# PROP BASE Output_Dir "Debug"
# PROP BASE Intermediate_Dir "Debug"
# PROP BASE Target_Dir ""
# PROP Use_MFC 0
# PROP Use_Debug_Libraries 1
# PROP Output_Dir "Debug"
# PROP Intermediate_Dir "Debug"
# PROP Ignore_Export_Lib 0
# PROP Target_Dir ""
# ADD BASE CPP /nologo /W3 /Gm /GX /ZI /Od /D "WIN32" /D "_DEBUG" /D "_WINDOWS" /D "_MBCS" /YX /FD /GZ /c
# ADD CPP /nologo /W3 /Gm /GX /ZI /Od /I "../include/" /I "memleak/" /D "WIN32" /D "_DEBUG" /D "_WINDOWS" /D "_MBCS" /YX /FD /GZ /c
# ADD BASE MTL /nologo /D "_DEBUG" /mktyplib203 /win32
# ADD MTL /nologo /D "_DEBUG" /mktyplib203 /win32
# SUBTRACT MTL /Oicf
# ADD BASE RSC /l 0x409 /d "_DEBUG"
# ADD RSC /l 0x409 /d "_DEBUG"
BSC32=bscmake.exe
# ADD BASE BSC32 /nologo
# ADD BSC32 /nologo
LINK32=link.exe
# ADD BASE LINK32 kernel32.lib user32.lib gdi32.lib winspool.lib comdlg32.lib advapi32.lib shell32.lib ole32.lib oleaut32.lib uuid.lib odbc32.lib odbccp32.lib /nologo /subsystem:windows /debug /machine:I386 /pdbtype:sept
# ADD LINK32 alleg.lib allegttf.lib zdll.lib /nologo /debug /machine:I386 /nodefaultlib:"LIBC" /out:"../bin/phoenix.exe" /pdbtype:sept
# SUBTRACT LINK32 /pdb:none

!ENDIF 

# Begin Target

# Name "phoenix - Win32 Release"
# Name "phoenix - Win32 Debug"
# Begin Group "Source Files"

# PROP Default_Filter "cpp;c;cxx;rc;def;r;odl;idl;hpj;bat"
# Begin Group "DMS"

# PROP Default_Filter ""
# Begin Source File

SOURCE=..\src\dms\generic.c
# End Source File
# End Group
# Begin Group "VFS"

# PROP Default_Filter ""
# Begin Source File

SOURCE=..\src\vfile\msdos.c
# End Source File
# Begin Source File

SOURCE=..\src\vfile\root.c
# End Source File
# End Group
# Begin Source File

SOURCE=..\src\debug.c
# End Source File
# Begin Source File

SOURCE=..\src\dms2.c
# End Source File
# Begin Source File

SOURCE=..\src\dynld.c
# End Source File
# Begin Source File

SOURCE=..\src\error.c
# End Source File
# Begin Source File

SOURCE=..\src\events.c
# End Source File
# Begin Source File

SOURCE=..\src\exports.c
# End Source File
# Begin Source File

SOURCE=..\src\font.c
# End Source File
# Begin Source File

SOURCE=..\src\grfx2.c
# End Source File
# Begin Source File

SOURCE=..\src\image.c
# End Source File
# Begin Source File

SOURCE=..\src\ini.c
# End Source File
# Begin Source File

SOURCE=..\src\keyboard.c
# End Source File
# Begin Source File

SOURCE=..\src\list.c
# End Source File
# Begin Source File

SOURCE=..\src\main.c
# End Source File
# Begin Source File

SOURCE=..\src\metrics.c
# End Source File
# Begin Source File

SOURCE=..\src\mouse.c
# End Source File
# Begin Source File

SOURCE=..\src\registry.c
# End Source File
# Begin Source File

SOURCE=..\src\resource.c
# End Source File
# Begin Source File

SOURCE=..\src\screen.c
# End Source File
# Begin Source File

SOURCE=.\Script1.rc
# End Source File
# Begin Source File

SOURCE=..\src\tasks.c
# End Source File
# Begin Source File

SOURCE=..\src\text.c
# End Source File
# Begin Source File

SOURCE=..\src\thread.c
# End Source File
# Begin Source File

SOURCE=..\src\timer.c
# End Source File
# Begin Source File

SOURCE=..\src\utext.c
# End Source File
# Begin Source File

SOURCE=..\src\vfile.c
# End Source File
# Begin Source File

SOURCE=..\src\win32fix.c
# End Source File
# End Group
# Begin Group "Header Files"

# PROP Default_Filter "h;hpp;hxx;hm;inl"
# Begin Source File

SOURCE=..\include\allegttf.h
# End Source File
# Begin Source File

SOURCE=..\include\button.h
# End Source File
# Begin Source File

SOURCE=..\include\canvas.h
# End Source File
# Begin Source File

SOURCE=..\include\checkbox.h
# End Source File
# Begin Source File

SOURCE=..\include\debug.h
# End Source File
# Begin Source File

SOURCE=..\include\dms.h
# End Source File
# Begin Source File

SOURCE=..\include\dynld.h
# End Source File
# Begin Source File

SOURCE=..\include\error.h
# End Source File
# Begin Source File

SOURCE=..\include\events.h
# End Source File
# Begin Source File

SOURCE=..\include\font.h
# End Source File
# Begin Source File

SOURCE=..\include\gfx.h
# End Source File
# Begin Source File

SOURCE=..\include\grfx.h
# End Source File
# Begin Source File

SOURCE=..\include\groupbox.h
# End Source File
# Begin Source File

SOURCE=..\include\gs.h
# End Source File
# Begin Source File

SOURCE=..\include\image.h
# End Source File
# Begin Source File

SOURCE=..\include\ini.h
# End Source File
# Begin Source File

SOURCE=..\include\internal.h
# End Source File
# Begin Source File

SOURCE=..\include\kernel.h
# End Source File
# Begin Source File

SOURCE=..\include\keyboard.h
# End Source File
# Begin Source File

SOURCE=..\include\label.h
# End Source File
# Begin Source File

SOURCE=..\include\list.h
# End Source File
# Begin Source File

SOURCE=..\include\listbox.h
# End Source File
# Begin Source File

SOURCE=..\include\listview.h
# End Source File
# Begin Source File

SOURCE=..\include\lwp.h
# End Source File
# Begin Source File

SOURCE=..\include\menu.h
# End Source File
# Begin Source File

SOURCE=..\include\metrics.h
# End Source File
# Begin Source File

SOURCE=..\include\mouse.h
# End Source File
# Begin Source File

SOURCE=..\include\platform.h
# End Source File
# Begin Source File

SOURCE=..\include\progress.h
# End Source File
# Begin Source File

SOURCE=..\include\registry.h
# End Source File
# Begin Source File

SOURCE=..\include\resource.h
# End Source File
# Begin Source File

SOURCE=..\include\screen.h
# End Source File
# Begin Source File

SOURCE=..\include\scrollbar.h
# End Source File
# Begin Source File

SOURCE=..\include\skin.h
# End Source File
# Begin Source File

SOURCE=..\include\slider.h
# End Source File
# Begin Source File

SOURCE=..\include\tasks.h
# End Source File
# Begin Source File

SOURCE=..\include\text.h
# End Source File
# Begin Source File

SOURCE=..\include\textbox.h
# End Source File
# Begin Source File

SOURCE=..\include\thread.h
# End Source File
# Begin Source File

SOURCE=..\include\timer.h
# End Source File
# Begin Source File

SOURCE=..\include\treeview.h
# End Source File
# Begin Source File

SOURCE=..\include\types.h
# End Source File
# Begin Source File

SOURCE=..\include\vfile.h
# End Source File
# Begin Source File

SOURCE=..\include\widget.h
# End Source File
# Begin Source File

SOURCE=..\include\window.h
# End Source File
# Begin Source File

SOURCE=..\include\zconf.h
# End Source File
# Begin Source File

SOURCE=..\include\zlib.h
# End Source File
# End Group
# Begin Group "Other Files"

# PROP Default_Filter ""
# End Group
# End Target
# End Project
