# oZone Makefile

CFLAGS   = -g -O3 -funroll-loops -Iinclude
CPPFLAGS = -g -O3 -funroll-loops -Iinclude

REMOVE = rm -f
OBJ_DIR = obj
DYNLDLNK = ./dynldlnk
MAIN = ./bin/main
OBJ_LIST2 = $(OBJ_DIR)/vfile/linux.o
LIB_LIST = `allegro-config --libs` -lz
LIB_DYNLNK = -lz

include common.mak 

