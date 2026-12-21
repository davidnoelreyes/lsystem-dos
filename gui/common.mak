# Phoenix 1.2 Makefile
# Written by Lukas Lipka and Julien Etelain

OBJ_LIST1 = \
$(OBJ_DIR)/main.o \
$(OBJ_DIR)/debug.o \
$(OBJ_DIR)/vfile.o \
$(OBJ_DIR)/registry.o \
$(OBJ_DIR)/ini.o \
$(OBJ_DIR)/screen.o \
$(OBJ_DIR)/metrics.o \
$(OBJ_DIR)/mouse.o \
$(OBJ_DIR)/keyboard.o \
$(OBJ_DIR)/tasks.o \
$(OBJ_DIR)/events.o \
$(OBJ_DIR)/exports.o \
$(OBJ_DIR)/image.o \
$(OBJ_DIR)/text.o \
$(OBJ_DIR)/list.o \
$(OBJ_DIR)/resource.o \
$(OBJ_DIR)/error.o \
$(OBJ_DIR)/timer.o \
$(OBJ_DIR)/thread.o \
$(OBJ_DIR)/font.o \
$(OBJ_DIR)/utext.o \
$(OBJ_DIR)/vfile/root.o \
$(OBJ_DIR)/dms/generic.o \
$(OBJ_DIR)/grfx2.o \
$(OBJ_DIR)/dms2.o \
$(OBJ_DIR)/dynld.o

APPOBJ = \
$(OBJ_DIR)/xapps/desktop.o \
$(OBJ_DIR)/xapps/sample.o \
$(OBJ_DIR)/xapps/nav.o \
$(OBJ_DIR)/xapps/calc.o \
$(OBJ_DIR)/xapps/snote.o \
$(OBJ_DIR)/xapps/o3pad.o \
$(OBJ_DIR)/xapps/regedit.o \
$(OBJ_DIR)/xapps/immagine.o \
$(OBJ_DIR)/xapps/setscr.o \
$(OBJ_DIR)/xapps/setmouse.o \
$(OBJ_DIR)/xapps/resedit.o \
$(OBJ_DIR)/xapps/about.o \
$(OBJ_DIR)/xapps/snake.o \
$(OBJ_DIR)/xapps/kedit.o \
$(OBJ_DIR)/xapps/setkeyb.o \
$(OBJ_DIR)/xapps/mines.o \
$(OBJ_DIR)/xapps/setwall.o \
$(OBJ_DIR)/xapps/settheme.o \
$(OBJ_DIR)/xapps/console.o \
$(OBJ_DIR)/xapps/rundos.o \
$(OBJ_DIR)/xapps/dfmsinfo.o \
$(OBJ_DIR)/xapps/openwth.o \
$(OBJ_DIR)/xapps/xsystem.o \
$(OBJ_DIR)/xapps/test.o \
$(OBJ_DIR)/xapps/ssplay.o \
$(OBJ_DIR)/xapps/setvol.o \
$(OBJ_DIR)/xapps/setlib.o \
$(OBJ_DIR)/xapps/imgor.o \
$(OBJ_DIR)/xapps/run.o \
$(OBJ_DIR)/xapps/ttt.o \
$(OBJ_DIR)/xapps/sandbox.o \
$(OBJ_DIR)/xapps/convmpeg.o \
$(OBJ_DIR)/xapps/laby.o


APPLD = \
bin/xapps/desktop.app \
bin/xapps/sample.app \
bin/xapps/nav.app \
bin/xapps/calc.app \
bin/xapps/snote.app \
bin/xapps/o3pad.app \
bin/xapps/regedit.app \
bin/xapps/immagine.app \
bin/xapps/setscr.app \
bin/xapps/setmouse.app \
bin/xapps/resedit.app \
bin/xapps/about.app \
bin/xapps/snake.app \
bin/xapps/kedit.app \
bin/xapps/setkeyb.app \
bin/xapps/mines.app \
bin/xapps/setwall.app \
bin/xapps/settheme.app \
bin/xapps/console.app \
bin/xapps/rundos.app \
bin/xapps/dfmsinfo.app \
bin/xapps/openwth.app \
bin/xapps/xsystem.app \
bin/xapps/test.app \
bin/xapps/ssplay.app \
bin/xapps/setvol.app \
bin/xapps/setlib.app \
bin/xapps/imgor.app \
bin/xapps/run.app \
bin/xapps/ttt.app \
bin/xapps/sandbox.app \
bin/xapps/convmpeg.app \
bin/xapps/laby.app


LIBOBJ = \
$(OBJ_DIR)/xlib/widget.o \
$(OBJ_DIR)/xlib/widget/iwidget.o \
$(OBJ_DIR)/xlib/widget/wclass.o \
$(OBJ_DIR)/xlib/widget/spliter.o \
$(OBJ_DIR)/xlib/skin.o \
$(OBJ_DIR)/xlib/bmp.o \
$(OBJ_DIR)/xlib/button.o \
$(OBJ_DIR)/xlib/label.o \
$(OBJ_DIR)/xlib/progress.o \
$(OBJ_DIR)/xlib/checkbox.o \
$(OBJ_DIR)/xlib/clipbrd.o \
$(OBJ_DIR)/xlib/window.o \
$(OBJ_DIR)/xlib/menu.o \
$(OBJ_DIR)/xlib/scrllbar.o \
$(OBJ_DIR)/xlib/listbox.o \
$(OBJ_DIR)/xlib/textbox.o \
$(OBJ_DIR)/xlib/canvas.o \
$(OBJ_DIR)/xlib/treeview.o \
$(OBJ_DIR)/xlib/groupbox.o \
$(OBJ_DIR)/xlib/slider.o \
$(OBJ_DIR)/xlib/listview.o \
$(OBJ_DIR)/xlib/iodlg.o \
$(OBJ_DIR)/xlib/combobox.o \
$(OBJ_DIR)/xlib/fprop.o \
$(OBJ_DIR)/xlib/tabbook.o \
$(OBJ_DIR)/xlib/cp.o \
$(OBJ_DIR)/xlib/toolbar.o \
$(OBJ_DIR)/xlib/prevscr.o \
$(OBJ_DIR)/xlib/conlib.o \
$(OBJ_DIR)/xlib/colsel.o \
$(OBJ_DIR)/xlib/fms2.o \
$(OBJ_DIR)/xlib/sound.o \
$(OBJ_DIR)/xlib/memfile.o \
$(OBJ_DIR)/xlib/grfx.o

LIBLD = \
bin/xlib/widget.dl \
bin/xlib/skin.dl \
bin/xlib/bmp.dl \
bin/xlib/clipbrd.dl \
bin/xlib/button.dl \
bin/xlib/label.dl \
bin/xlib/progress.dl \
bin/xlib/checkbox.dl \
bin/xlib/window.dl \
bin/xlib/menu.dl \
bin/xlib/scrllbar.dl \
bin/xlib/listbox.dl \
bin/xlib/textbox.dl \
bin/xlib/canvas.dl \
bin/xlib/treeview.dl \
bin/xlib/groupbox.dl \
bin/xlib/slider.dl \
bin/xlib/listview.dl \
bin/xlib/iodlg.dl \
bin/xlib/combobox.dl \
bin/xlib/fprop.dl \
bin/xlib/tabbook.dl \
bin/xlib/cp.dl \
bin/xlib/toolbar.dl \
bin/xlib/png.dl \
bin/xlib/mpeg2.dl \
bin/xlib/prevscr.dl \
bin/xlib/conlib.dl \
bin/xlib/colsel.dl \
bin/xlib/fms2.dl \
bin/xlib/grfx.dl \
bin/xlib/sound.dl \
bin/xlib/mp3.dl \
bin/xlib/memfile.dl \
bin/xlib/jpg.dl

JPGOBJ = obj/dms/jpg/jpgalleg.o obj/dms/jpg/io.o obj/dms/jpg/encode.o obj/dms/jpg/decode.o obj/dms/jpg/color.o

PNGOBJ = obj/dms/png/png.o \
obj/dms/png/pngset.o \
obj/dms/png/pngget.o \
obj/dms/png/pngrutil.o \
obj/dms/png/pngtrans.o \
obj/dms/png/pngwutil.o \
obj/dms/png/pngread.o \
obj/dms/png/pngrio.o \
obj/dms/png/pngwio.o \
obj/dms/png/pngwrite.o \
obj/dms/png/pngrtran.o \
obj/dms/png/pngwtran.o \
obj/dms/png/pngmem.o \
obj/dms/png/pngerror.o \
obj/dms/png/pngpread.o \
obj/xlib/png.o

MP3OBJ=obj/dms/mp3/decoder/layer2.o \
obj/dms/mp3/decoder/layer3.o \
obj/dms/mp3/decoder/interface.o \
obj/dms/mp3/decoder/decode_i386.o \
obj/dms/mp3/decoder/dct64_i386.o \
obj/dms/mp3/decoder/common.o \
obj/dms/mp3/mp3.o \
obj/dms/mp3/decoder/tabinit.o

MPEGOBJ=obj/dms/mpeg2/mpeg2.o -lmpeg2


all : $(OBJ_DIR)/dynldlnk.o $(DYNLDLNK) $(LIBOBJ) $(LIBLD) $(APPOBJ) $(APPLD) $(OBJ_LIST1) $(OBJ_LIST2) $(MAIN)
	@echo Codename Phoenix has been built.

$(DYNLDLNK) : obj/dynldlnk.o
	gcc -g -o $(DYNLDLNK) obj/dynldlnk.o $(LIB_DYNLNK)

$(MAIN) : $(OBJ_LIST1) $(OBJ_LIST2)
	gcc -g -o $(MAIN) $(OBJ_LIST1) $(OBJ_LIST2) $(LIB_LIST)

$(OBJ_DIR)/xlib/%.o: src/xlib/%.c
	gcc $(CFLAGS) -c $< -o $@

$(OBJ_DIR)/xapps/%.o: src/xapps/%.c
	gcc $(CFLAGS) -c $< -o $@

$(OBJ_DIR)/xlib/%.o: src/dms/%.c
	gcc $(CFLAGS) -c $< -o $@

$(OBJ_DIR)/xlib/widget/%.o: src/dms/widget/%.c
	gcc $(CFLAGS) -c $< -o $@

$(OBJ_DIR)/vfile/%.o: src/vfile/%.c
	gcc $(CFLAGS) -c $< -o $@

$(OBJ_DIR)/%.o: src/%.c
	gcc $(CFLAGS) -c $< -o $@

bin/xapps/%.app: $(OBJ_DIR)/xapps/%.o
	$(DYNLDLNK) $@ $<

obj/dms/png/%.o: src/dms/png/%.c
	gcc $(CFLAGS) -c $< -o $@

obj/dms/mpeg2/%.o: src/dms/mpeg2/%.c
	gcc $(CFLAGS) -c $< -o $@


obj/dms/mp3/decoder/%.o: src/dms/mp3/decoder/%.c
	gcc $(CFLAGS) -c $< -o $@

obj/dms/mp3/%.o: src/dms/mp3/%.c
	gcc $(CFLAGS) -c $< -o $@

obj/dms/jpg/%.o: src/dms/jpg/%.c
	gcc $(CFLAGS) -c $< -o $@

obj/dms/jpg/%.o: src/dms/jpg/i386/%.s
	$(CC) -g -x assembler-with-cpp -Iinclude -c $< -o $@

bin/xlib/jpg.dl: $(JPGOBJ)
	$(DYNLDLNK) bin/xlib/jpg.dl $(JPGOBJ)

bin/xlib/mp3.dl: $(MP3OBJ)
	$(DYNLDLNK) bin/xlib/mp3.dl $(MP3OBJ)

bin/xlib/png.dl: $(PNGOBJ)
	$(DYNLDLNK) bin/xlib/png.dl $(PNGOBJ)

bin/xlib/mpeg2.dl: $(MPEGOBJ)
	$(DYNLDLNK) bin/xlib/mpeg2.dl $(MPEGOBJ)


bin/xapps/setscr.app: $(OBJ_DIR)/xapps/setscr.o res/setscr.res
	$(DYNLDLNK) -Rres/setscr.res bin/xapps/setscr.app $(OBJ_DIR)/xapps/setscr.o

bin/xapps/ssplay.app: $(OBJ_DIR)/xapps/ssplay.o res/ssplay.res
	$(DYNLDLNK) -Rres/ssplay.res bin/xapps/ssplay.app $(OBJ_DIR)/xapps/ssplay.o

bin/xapps/run.app: $(OBJ_DIR)/xapps/run.o res/run.res
	$(DYNLDLNK) -Rres/run.res bin/xapps/run.app $(OBJ_DIR)/xapps/run.o

bin/xapps/sample.app: $(OBJ_DIR)/xapps/sample.o res/sample.res
	$(DYNLDLNK) -Rres/sample.res bin/xapps/sample.app $(OBJ_DIR)/xapps/sample.o

bin/xapps/snake.app: $(OBJ_DIR)/xapps/snake.o res/snake.res
	$(DYNLDLNK) -Rres/snake.res bin/xapps/snake.app $(OBJ_DIR)/xapps/snake.o

bin/xapps/console.app: $(OBJ_DIR)/xapps/console.o res/cons.res
	$(DYNLDLNK) -Rres/cons.res bin/xapps/console.app $(OBJ_DIR)/xapps/console.o

bin/xapps/about.app: $(OBJ_DIR)/xapps/about.o res/about.res
	$(DYNLDLNK) -Rres/about.res bin/xapps/about.app $(OBJ_DIR)/xapps/about.o

bin/xapps/imgor.app: $(OBJ_DIR)/xapps/imgor.o res/imgor.res
	$(DYNLDLNK) -Rres/imgor.res bin/xapps/imgor.app $(OBJ_DIR)/xapps/imgor.o

bin/xlib/fms2.dl: $(OBJ_DIR)/xlib/fms2.o res/fms2.res
	$(DYNLDLNK) -Rres/fms2.res bin/xlib/fms2.dl $(OBJ_DIR)/xlib/fms2.o

bin/xlib/prevscr.dl: $(OBJ_DIR)/xlib/prevscr.o res/prvscr.res
	$(DYNLDLNK) -Rres/prvscr.res bin/xlib/prevscr.dl $(OBJ_DIR)/xlib/prevscr.o

bin/xlib/cp.dl: $(OBJ_DIR)/xlib/cp.o res/cp.res
	$(DYNLDLNK) -Rres/cp.res bin/xlib/cp.dl $(OBJ_DIR)/xlib/cp.o

bin/xlib/widget.dl: $(OBJ_DIR)/xlib/widget.o $(OBJ_DIR)/xlib/widget/iwidget.o $(OBJ_DIR)/xlib/widget/wclass.o $(OBJ_DIR)/xlib/widget/spliter.o
	$(DYNLDLNK) bin/xlib/widget.dl $(OBJ_DIR)/xlib/widget.o $(OBJ_DIR)/xlib/widget/iwidget.o $(OBJ_DIR)/xlib/widget/wclass.o $(OBJ_DIR)/xlib/widget/spliter.o

bin/xlib/%.dl: $(OBJ_DIR)/xlib/%.o
	$(DYNLDLNK) $@ $<

clean:
	$(REMOVE) $(OBJ_DIR)/*.o
	$(REMOVE) $(OBJ_DIR)/xlib/*.o
	$(REMOVE) $(OBJ_DIR)/xlib/widget/*.o
	$(REMOVE) $(OBJ_DIR)/xapps/*.o
	$(REMOVE) $(OBJ_DIR)/dms/*.o
	$(REMOVE) $(OBJ_DIR)/dms/png/*.o
	$(REMOVE) $(OBJ_DIR)/dms/jpg/*.o
	$(REMOVE) $(OBJ_DIR)/dms/jpg/*.o
	$(REMOVE) $(OBJ_DIR)/dms/mp3/*.o
	$(REMOVE) $(OBJ_DIR)/dms/mp3/decoder*.o
	$(REMOVE) $(OBJ_DIR)/vfile/*.o
	$(REMOVE) bin/xapps/*.app
	$(REMOVE) bin/xlib/*.dl
