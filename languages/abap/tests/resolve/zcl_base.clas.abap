* Fixture for the reference tests of the ABAP pack: written for this repository, no foreign code.
CLASS zcl_base DEFINITION PUBLIC CREATE PUBLIC.
  PUBLIC SECTION.
    CONSTANTS c_limit TYPE i VALUE 5.
    METHODS get_title RETURNING VALUE(rv_title) TYPE string.
    METHODS make_child RETURNING VALUE(ro_child) TYPE REF TO zcl_child.
ENDCLASS.

CLASS zcl_base IMPLEMENTATION.
  METHOD get_title.
  ENDMETHOD.
  METHOD make_child.
    DATA lo_other TYPE REF TO zcl_other.
    ro_child = NEW zcl_child( ).
    lo_other->get_title( ).
    ro_child->get_title( ).
    me->get_title( ).
    get_title( ).
  ENDMETHOD.
ENDCLASS.
