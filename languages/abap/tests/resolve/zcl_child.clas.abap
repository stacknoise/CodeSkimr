CLASS zcl_child DEFINITION PUBLIC INHERITING FROM zcl_base CREATE PUBLIC.
  PUBLIC SECTION.
    INTERFACES zif_shape.
    METHODS get_title REDEFINITION.
    METHODS use_it IMPORTING !io_base TYPE REF TO zcl_base
                   RAISING   zcx_failure.
ENDCLASS.

CLASS zcl_child IMPLEMENTATION.
  METHOD get_title.
    super->get_title( ).
  ENDMETHOD.
  METHOD zif_shape~area.
  ENDMETHOD.
  METHOD use_it.
    DATA(lo_self) = NEW zcl_child( ).
    io_base->get_title( ).
    lo_self->use_it( io_base = io_base ).
    DATA(lv_limit) = zcl_base=>c_limit.
    zcl_other=>get_title( ).
    CALL FUNCTION 'Z_SEND_IT' EXPORTING iv_title = lv_limit.
    RAISE EXCEPTION TYPE zcx_failure.
  ENDMETHOD.
ENDCLASS.
