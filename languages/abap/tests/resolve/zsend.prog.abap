REPORT zsend.
FUNCTION z_send_it.
ENDFUNCTION.
DATA go_shape TYPE REF TO zif_shape.
go_shape->area( ).
cl_outside=>get_title( ).
zcl_other=>get_title( ).
DATA(go_other) = NEW zcl_other( ).
CREATE OBJECT go_third TYPE zcl_other.
SET HANDLER go_other->fire.
SET HANDLER zcl_other=>get_title.
CLASS zcl_listener DEFINITION.
  PUBLIC SECTION.
    METHODS on_click FOR EVENT clicked OF zcl_other.
ENDCLASS.
SUBMIT zmain AND RETURN.
INCLUDE zinc.
INCLUDE TYPE zs_row.
INCLUDE zunknown.
