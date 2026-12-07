#version 450
#extension GL_ARB_shader_draw_parameters : require
#ifndef READ_DRAW_ID
#define READ_DRAW_ID 0
#endif
layout(location=0) flat out uvec4 color;
void main(){
	uint v=uint(gl_VertexIndex),i=uint(gl_InstanceIndex);
	vec2 corners[6]=vec2[](vec2(0,0),vec2(1,0),vec2(0,1),vec2(0,1),vec2(1,0),vec2(1,1));
	vec2 p=vec2(i%8,(i/8)%8)+corners[v%6];
	gl_Position=vec4(p/4-1,0,1);
	uint d=0;
#if READ_DRAW_ID
	d=uint(gl_DrawIDARB);
#endif
	color=uvec4(i+1,v/6+1,165+d,255);
}
