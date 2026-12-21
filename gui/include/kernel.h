/**
*	Platform information
*/
#include "platform.h"

#include "allegro.h"

#include "gs.h"
#include "types.h"
#include "list.h"
#include "error.h"
#include "dynld.h"
#include "debug.h"
#include "metrics.h"
#include "vfile.h"
#include "image.h"
#include "events.h"
#include "keyboard.h"
#include "mouse.h"
#include "tasks.h"
#include "registry.h"
#include "ini.h"
#include "grfx.h"
#include "screen.h"
#include "skin.h"
#include "text.h"
#include "utext.h"
#include "dms2.h"
#include "thread.h"
#include "timer.h"
#include "gfx.h"
#include "font.h"

/**
*	Kernel information
*/
extern char* KernelName;
extern char* KernelCopyright;
extern int   KernelVersion;
extern char* KernelTextVersion;
extern TApplication SystemApp;

#define SysPoll() PollEvents(); TimersPoll(); PollTasks()
