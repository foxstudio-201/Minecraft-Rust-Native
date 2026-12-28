import java.io.*;import java.lang.reflect.*;import java.util.*;import it.unimi.dsi.fastutil.HashCommon;import it.unimi.dsi.fastutil.longs.*;
public class SourceFluidSchedulerFastutilOracle{
 static Field nf,kf,vf,zf; static PrintWriter o; static int step; static void snap(Long2LongOpenHashMap m)throws Exception{int n=nf.getInt(m);long[] k=(long[])kf.get(m),v=(long[])vf.get(m);o.printf("M\t%d\t%d\t%d\t%b%n",step,n,m.size(),zf.getBoolean(m));if(zf.getBoolean(m))o.printf("S\t%d\t%d\t0\t%d%n",step,n,v[n]);for(int i=0;i<n;i++)if(k[i]!=0)o.printf("S\t%d\t%d\t%d\t%d%n",step,i,k[i],v[i]);int i=0;var it=Long2LongMaps.fastIterator(m);while(it.hasNext()){var e=it.next();o.printf("T\t%d\t%d\t%d\t%d%n",step,i++,e.getLongKey(),e.getLongValue());}}
 static void op(Long2LongOpenHashMap m,String what,long k,long value)throws Exception{long old=switch(what){case "put"->m.put(k,value);case "remove"->m.remove(k);default->throw new AssertionError(what);};o.printf("O\t%d\t%s\t%d\t%d\t%d%n",++step,what,k,value,old);snap(m);}
 static long pack(int x,int z){return (x&0xffffffffL)|((z&0xffffffffL)<<32);}
 public static void main(String[]a)throws Exception{Class<?> c=Long2LongOpenHashMap.class;nf=c.getDeclaredField("n");kf=c.getDeclaredField("key");vf=c.getDeclaredField("value");zf=c.getDeclaredField("containsNullKey");for(var f:List.of(nf,kf,vf,zf))f.setAccessible(true);
 try(var writer=new PrintWriter(a[0])){o=writer;var m=new Long2LongOpenHashMap();m.defaultReturnValue(Long.MAX_VALUE);o.printf("O\t%d\tinit\t0\t0\t%d%n",step,Long.MAX_VALUE);snap(m);
 var collisions=new ArrayList<Long>();for(int z=-32;z<=32&&collisions.size()<8;z++)for(int x=-32;x<=32&&collisions.size()<8;x++){long k=pack(x,z);if(k!=0&&(HashCommon.mix(k)&31)==31)collisions.add(k);}op(m,"put",0,100);for(int i=0;i<collisions.size();i++)op(m,"put",collisions.get(i),101+i);
 // actual fast iterator deletes entries in wrap cluster and updates others in-place.
 o.printf("O\t%d\titerator_begin\t0\t0\t0%n",++step);int j=0;var it=Long2LongMaps.fastIterator(m);while(it.hasNext()){var e=it.next();long k=e.getLongKey(),old=e.getLongValue();boolean del=(j%3!=1);long nv=old+1000;if(del)it.remove();else e.setValue(nv);o.printf("I\t%d\t%d\t%d\t%d\t%s\t%d%n",step,j++,k,old,del?"remove":"set",del?Long.MAX_VALUE:nv);}snap(m);
 for(int i=0;i<collisions.size();i++)op(m,"put",collisions.get(i),200+i);op(m,"put",0,500);op(m,"remove",collisions.get(2),0);op(m,"put",collisions.get(2),777);
 // cross actual backing32->64->128, then shrink via ordinary remove. Mixed signed chunk coordinates.
 var extra=new ArrayList<Long>();for(int i=0;i<64;i++){long k=pack(i+100,-i-100);extra.add(k);op(m,"put",k,900-i);}
 for(int i=0;i<extra.size();i++)op(m,"remove",extra.get(i),0);
 // absent removal and value replacement, final iterator keep/remove mixed.
 op(m,"remove",pack(-999,999),0);op(m,"put",0,501);
 o.printf("O\t%d\titerator_begin\t0\t0\t0%n",++step);j=0;it=Long2LongMaps.fastIterator(m);while(it.hasNext()){var e=it.next();long k=e.getLongKey(),old=e.getLongValue();boolean del=(j++%2==0);long nv=old-20;if(del)it.remove();else e.setValue(nv);o.printf("I\t%d\t%d\t%d\t%d\t%s\t%d%n",step,j-1,k,old,del?"remove":"set",del?Long.MAX_VALUE:nv);}snap(m);
 o.printf("END\t%d%n",step);
 }
 }
}
