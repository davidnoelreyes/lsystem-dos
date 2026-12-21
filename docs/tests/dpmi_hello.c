/* Prueba DJGPP (compilar con i586-pc-msdosdjgpp-gcc)
 * i586-pc-msdosdjgpp-gcc -O2 -o DPMIHEL.EXE dpmi_hello.c
 */
#include <dpmi.h>
#include <go32.h>
#include <stdio.h>
#include <sys/nearptr.h>

int main(void) {
    __dpmi_regs regs;
    __dpmi_meminfo meminfo;

    /* INT 21h AH=09h via DPMI (modo real) */
    regs.x.ax = 0x0900;
    regs.x.dx = 0;
    regs.x.ds = __tb & 0xFFFF;
    /* escribir "$" string en transfer buffer */
    dosmemput("Hola desde DPMI!\r\n$", 19, __tb);
    __dpmi_int(0x21, &regs);

    /* Mapeo fisico (ejemplo: VGA) */
    meminfo.address = 0x000A0000;
    meminfo.size = 0x20000;
    if (__dpmi_physical_address_mapping(&meminfo) == 0) {
        printf("Mapped phys=0x%08lx handle=0x%08lx\n", meminfo.address, meminfo.handle);
        __dpmi_free_physical_address_mapping(&meminfo);
    } else {
        printf("Physical mapping not supported\n");
    }
    return 0;
}
