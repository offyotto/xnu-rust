/* Host-only harness. Algorithm bodies come from unchanged libkern/zlib/*.c. */
#include <libkern/zlib.h>
#include <stdlib.h>
#include <string.h>
#include <stdint.h>
#include <stddef.h>

extern int xnu_oracle_zlib_deflateInit2_(z_streamp,int,int,int,int,int,const char*,int);
extern int xnu_oracle_zlib_deflate(z_streamp,int);
extern int xnu_oracle_zlib_deflateEnd(z_streamp);
extern int xnu_oracle_zlib_inflateInit2_(z_streamp,int,const char*,int);
extern int xnu_oracle_zlib_inflate(z_streamp,int);
extern int xnu_oracle_zlib_inflateEnd(z_streamp);
extern int xnu_oracle_zlib_deflateSetDictionary(z_streamp,const Bytef*,uInt);
extern int xnu_oracle_zlib_inflateSetDictionary(z_streamp,const Bytef*,uInt);

void xnu_oracle_zlib_panic(const char *format, ...) { (void)format; abort(); }
void xnu_rust_zlib_panic(const char *format, ...) { (void)format; abort(); }
static void *allocate(void *opaque, unsigned n, unsigned s) { (void)opaque; return calloc(n,s); }
static void release(void *opaque, void *p) { (void)opaque; free(p); }

size_t oracle_stream_size(void) { return sizeof(z_stream); }
size_t oracle_stream_align(void) { return _Alignof(z_stream); }
size_t oracle_stream_offset(unsigned field) {
    const size_t offsets[]={offsetof(z_stream,next_in),offsetof(z_stream,avail_in),offsetof(z_stream,total_in),offsetof(z_stream,next_out),offsetof(z_stream,avail_out),offsetof(z_stream,total_out),offsetof(z_stream,msg),offsetof(z_stream,state),offsetof(z_stream,zalloc),offsetof(z_stream,zfree),offsetof(z_stream,opaque),offsetof(z_stream,data_type),offsetof(z_stream,adler),offsetof(z_stream,reserved)};
    return field < sizeof(offsets)/sizeof(*offsets) ? offsets[field] : (size_t)-1;
}

/* Exactly one complete compression/decompression transaction per invocation. */
int oracle_codec(int encode, int level, int strategy, int window,
 const unsigned char *input, unsigned input_len, unsigned char *output,
 unsigned output_cap, unsigned *written, unsigned long *checksum,
 const unsigned char *dict, unsigned dict_len) {
 z_stream s; memset(&s,0,sizeof(s));s.zalloc=allocate;s.zfree=release;
 s.next_in=(unsigned char*)input;s.avail_in=input_len;s.next_out=output;s.avail_out=output_cap;
 int r=encode?xnu_oracle_zlib_deflateInit2_(&s,level,Z_DEFLATED,window,8,strategy,ZLIB_VERSION,sizeof(s)):xnu_oracle_zlib_inflateInit2_(&s,window,ZLIB_VERSION,sizeof(s));
 if(r){*written=0;*checksum=s.adler;return r;}
 if(encode && dict_len){r=xnu_oracle_zlib_deflateSetDictionary(&s,dict,dict_len);if(r){xnu_oracle_zlib_deflateEnd(&s);return r;}}
 r=encode?xnu_oracle_zlib_deflate(&s,Z_FINISH):xnu_oracle_zlib_inflate(&s,Z_FINISH);
 if(!encode && r==Z_NEED_DICT && dict_len){r=xnu_oracle_zlib_inflateSetDictionary(&s,dict,dict_len);if(r==Z_OK)r=xnu_oracle_zlib_inflate(&s,Z_FINISH);}
 *written=(unsigned)s.total_out;*checksum=s.adler;
 if(encode)xnu_oracle_zlib_deflateEnd(&s);else xnu_oracle_zlib_inflateEnd(&s);
 return r;
}
extern int xnu_oracle_zlib_deflateParams(z_streamp,int,int);
int oracle_parameter_transition(int old_level,int new_level,
 const unsigned char *input,unsigned len,unsigned char *out,unsigned cap,unsigned *written) {
 z_stream s;memset(&s,0,sizeof(s));s.zalloc=allocate;s.zfree=release;s.next_out=out;s.avail_out=cap;
 int r=xnu_oracle_zlib_deflateInit2_(&s,old_level,Z_DEFLATED,15,8,0,ZLIB_VERSION,sizeof(s));if(r)return r;
 s.next_in=(unsigned char*)input;s.avail_in=len/2;
 r=xnu_oracle_zlib_deflate(&s,Z_NO_FLUSH);if(r!=Z_OK)goto done;
 r=xnu_oracle_zlib_deflateParams(&s,new_level,0);if(r!=Z_OK)goto done;
 s.next_in=(unsigned char*)input+len/2;s.avail_in=len-len/2;r=xnu_oracle_zlib_deflate(&s,Z_FINISH);
 done:*written=(unsigned)s.total_out;xnu_oracle_zlib_deflateEnd(&s);return r;
}
