CLASS zcl_user DEFINITION PUBLIC CREATE PUBLIC.
  PUBLIC SECTION.
    METHODS run.
ENDCLASS.

CLASS zcl_user IMPLEMENTATION.
  METHOD run.
    DATA lo_base TYPE REF TO zcl_base.
    DATA(lo_child) = lo_base->make_child( ).
    lo_child->get_title( ).
    lo_base->make_child( )->get_title( ).
    DATA(lo_again) = make_it( ).
    lo_again->get_title( ).
  ENDMETHOD.
ENDCLASS.
