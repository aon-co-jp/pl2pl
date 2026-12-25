import ctypes as c
import os
lib=c.CDLL(os.environ['RFAREA_LIB'])
grid_cell=lib.grid_cell
grid_cell.argtypes=[c.c_uint32]*3
grid_cell.restype=c.c_int32
render=lib.rfarea_render_text
render.argtypes=[c.c_char_p,c.c_size_t,c.c_void_p,c.c_size_t]
render.restype=c.c_ssize_t
def render_text(label):
    data=str(label).encode()
    n=render(data,len(data),None,0)
    if n<0: raise ValueError('invalid RFaRea input')
    buf=c.create_string_buffer(n+1)
    if render(data,len(data),buf,n)!=n:raise ValueError('invalid output')
    return buf.raw[:n].decode()
