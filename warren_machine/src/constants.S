;; - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -
;   Cell
;; - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -

; cell > (addr | con)

cell_strg   equ 0x40
cell_bits   equ 0x40
c_tbits     equ 0x02
c_tmask     equ (1<<c_tbits)-1
c_fbits     equ 0x02
c_vbits     equ cell_bits-c_tbits-c_fbits

c.ref       equ 0b00
c.con       equ 0b01
c.lis       equ 0b10
c.str       equ 0b11

%macro mk_cell 2
    shl %2, c_fbits+c_tbits
    lea %2, qword [%2+c.%1]
%endm

;; - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -
;   Cell Address
;; - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -

; cell > addr

c.addr_strg equ cell_strg
c.addr_bits equ c_vbits

ca_tbits    equ 0x02
ca_tmask    equ (1<<ca_tbits)-1

ca.reg      equ 0b00
ca.heap     equ 0b01
ca.stack    equ 0b10

%macro mk_addr 2
    shl %2, ca_tbits
    lea %2, qword [%2+ca.%1]
%endm

%macro mk_ca 2
    shl %2, ca_tbits+c_fbits+c_tbits
    lea %2, qword [%2+(ca.%1<<(c_fbits+c_tbits))+c.ref]
%endm

;; - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -
;   Cell Constant
;; - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -

; con > (flt | int | atm)

c.con_strg  equ cell_strg
c.con_bits  equ c_vbits

cc_tbits    equ 0x02
cc_tmask    equ (1<<cc_tbits)-1
cc_vbits    equ c.con_bits-cc_tbits

cc.flt      equ 0b00
cc.int      equ 0b01
cc.atm      equ 0b10

%macro mk_con 2
    shl %2, cc_tbits
    lea %2, qword [%2+cc.%1]
%endm

%macro mk_cc 2
    shl %2, cc_tbits+c_fbits+c_tbits
    lea %2, qword [%2+(cc.%1<<(c_fbits+c_tbits))+c.con]
%endm

;; - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -
;   Cell Constant Integer
;; - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -

; int > (tiny | huge)

cc.int_strg equ cell_strg
cc.int_bits equ cc_vbits

cci_tbits   equ 0x01
cci_tmask   equ (1<<cci_tbits)-1

cci.tiny    equ 0b0
cci.huge    equ 0b1

%macro mk_int 2
    shl %2, cci_tbits
    lea %2, qword [%2+cci.%1]
%endm

%macro mk_cci 2
    shl %2, cci_tbits+cc_tbits+c_fbits+c_tbits
    lea %2, qword [%2+((((cci.%1)<<cc_tbits)+cc.int)<<(c_fbits+c_tbits))+c.con]
%endm

;; - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -
;   Cell Constant Atom
;; - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -

; atm > (tiny | huge)

cc.atm_strg equ cell_strg
cc.atm_bits equ cc_vbits

cca_tbits   equ 0x01
cca_tmask   equ (1<<cca_tbits)-1

cca.tiny    equ 0b0
cca.huge    equ 0b1

%macro mk_atm 2
    shl %2, cci_tbits
    lea %2, qword [%2+cca.%1]
%endm

%macro mk_cca 2
    shl %2, cca_tbits+cc_tbits+c_fbits+c_tbits
    lea %2, qword [%2+((((cca.%1)<<cc_tbits)+cc.atm)<<(c_fbits+c_tbits))+c.con]
%endm

;; - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -
;   Arity
;; - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -

ar_bits     equ 0x08
ar_mask     equ 0x7f

;; - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -
;   Instruction
;; - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -

; insn > (rg | addr)

insn_strg   equ 0x40
insn_bits   equ 0x40
i_tbits     equ 0x06
i_tmask     equ (1<<i_tbits)-1
i_fbits     equ 0x02
i_vbits     equ insn_bits-i_tbits-i_fbits

;; - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -
;   Instruction Register
;; - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -

; insn > rg

i.rg_bits   equ 0x10

ir_tbits    equ 0x01
ir_tmask    equ (1<<ir_tbits)-1

ir.x        equ 0b0
ir.y        equ 0b1

%macro mk_rg 2
    shl %2, ir_tbits
    lea %2, qword [%2+ir.%1]
%endm

;; - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -
;   Instruction Address
;; - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -

; insn > addr

;; - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -
;   Instruction Indexing
;; - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -

swo_bits    equ (i_vbits-ar_bits)/0x4
swo_mask    equ (1<<swo_bits)-1

;; - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -
;   Predicate Address
;; - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -

p.addr_strg equ insn_strg
p.addr_bits equ 0x28

pa_tbits    equ 0x02
pa_tmask    equ (1<<pa_tbits)-1

pa.runtime  equ 0b00
pa.function equ 0b01
pa.compiled equ 0b10

;; - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -
;   Fail
;; - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -

false       equ 0x0
true        equ 0x1

;; - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -
;   Mode
;; - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -

m_read      equ 0x0
m_write     equ 0x1

;; - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -
;   Index
;; - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -

fail        equ 0x1*0x00
OC          equ 0x1*0x01
mode        equ 0x1*0x02
NoA         equ 0x1*0x03

code        equ 0x8*0x01
P           equ 0x8*0x02
L           equ 0x8*0x03
regs        equ 0x8*0x04
heap        equ 0x8*0x05
H           equ 0x8*0x06
S           equ 0x8*0x07
HB          equ 0x8*0x08
stck        equ 0x8*0x09
E           equ 0x8*0x0a
B           equ 0x8*0x0b
B0          equ 0x8*0x0c
trail       equ 0x8*0x0d
TR          equ 0x8*0x0e
