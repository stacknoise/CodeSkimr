CLASS zcl_a DEFINITION PUBLIC CREATE PUBLIC.
  PUBLIC SECTION.
    CONSTANTS c_limit TYPE i VALUE 5.
    CLASS-METHODS create RETURNING VALUE(ro_a) TYPE REF TO zcl_a.
    METHODS run.
    DATA mv_count TYPE i.
    TYPES ty_amount TYPE i.
    DATA mv_total TYPE ty_amount.
ENDCLASS.

CLASS zcl_a IMPLEMENTATION.
  METHOD create.
    ro_a = NEW zcl_a( ).
  ENDMETHOD.
  METHOD run.
    mv_count = mv_count + 1.
  ENDMETHOD.
ENDCLASS.
