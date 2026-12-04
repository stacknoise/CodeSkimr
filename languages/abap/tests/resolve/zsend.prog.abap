REPORT zsend.
FUNCTION z_send_it.
ENDFUNCTION.
DATA go_shape TYPE REF TO zif_shape.
go_shape->area( ).
cl_outside=>get_title( ).
zcl_other=>get_title( ).
