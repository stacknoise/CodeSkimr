CLASS zcl_b DEFINITION PUBLIC CREATE PUBLIC.
  PUBLIC SECTION.
    CLASS-METHODS create RETURNING VALUE(ro_b) TYPE REF TO zcl_b.
    METHODS go.
ENDCLASS.

CLASS zcl_b IMPLEMENTATION.
  METHOD create.
    ro_b = NEW zcl_b( ).
  ENDMETHOD.
  METHOD go.
    DATA(lo_a) = zcl_a=>create( ).
    lo_a->run( ).
    DATA(lo_x) = cl_outside=>create( ).
    DATA(lv_limit) = zcl_a=>c_limit.
  ENDMETHOD.
ENDCLASS.
