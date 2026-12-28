import net.minecraft.SharedConstants;import net.minecraft.server.Bootstrap;import net.minecraft.client.particle.*;import net.minecraft.core.particles.ParticleTypes;import net.minecraft.world.level.levelgen.LegacyRandomSource;import java.io.*;import java.lang.reflect.*;import java.util.*;
public class SporeMotionOracle {
 static Field field(Class<?> c,String n)throws Exception{while(c!=null){try{var f=c.getDeclaredField(n);f.setAccessible(true);return f;}catch(NoSuchFieldException e){c=c.getSuperclass();}}throw new NoSuchFieldException(n);}
 static double d(Particle p,String n)throws Exception{return field(p.getClass(),n).getDouble(p);}
 static int i(Particle p,String n)throws Exception{return field(p.getClass(),n).getInt(p);}
 static float f(Particle p,String n)throws Exception{return field(p.getClass(),n).getFloat(p);}
 static boolean b(Particle p,String n)throws Exception{return field(p.getClass(),n).getBoolean(p);}
 static String pos(Particle p)throws Exception{return d(p,"x")+"\t"+d(p,"y")+"\t"+d(p,"z")+"\t"+d(p,"xd")+"\t"+d(p,"yd")+"\t"+d(p,"zd");}
 public static void main(String[]a){try{SharedConstants.tryDetectVersion();Bootstrap.bootStrap();
 SpriteSet sprite=(SpriteSet)Proxy.newProxyInstance(SpriteSet.class.getClassLoader(),new Class[]{SpriteSet.class},(p,m,v)->null);
 var fall=new DripParticle.SporeBlossomFallProvider(sprite);var air=new SuspendedParticle.SporeBlossomAirProvider(sprite);
 try(var out=new PrintWriter(a[0])){for(int type=0;type<2;type++)for(int seed=0;seed<32;seed++){
 Particle p=type==0?fall.createParticle(ParticleTypes.FALLING_SPORE_BLOSSOM,null,8.5,112.7,8.5,0,0,0,new LegacyRandomSource(seed)):air.createParticle(ParticleTypes.SPORE_BLOSSOM_AIR,null,8.5,112.7,8.5,0,0,0,new LegacyRandomSource(seed));
 var life=i(p,"lifetime");var hasPhysics=b(p,"hasPhysics");out.printf("F\t%d\t%d\t%d\t%b\t%s\t%s\t%s\t%s\t%s\t%s\t%s\t%s%n",type,seed,life,hasPhysics,f(p,"gravity"),f(p,"friction"),f(p,"quadSize"),f(p,"bbWidth"),f(p,"bbHeight"),f(p,"rCol"),f(p,"gCol"),f(p,"bCol"));
 if(type==0&&!hasPhysics||type==1&&hasPhysics)throw new IllegalStateException("Unexpected source particle physics flag");
 // Null client only while measuring unoccluded-air trajectories; actual source falling collision remains a separate test.
 if(type==0)field(p.getClass(),"hasPhysics").setBoolean(p,false);
 out.printf("T\t0\t%d\t%d\t%b\t%s%n",i(p,"age"),i(p,"lifetime"),b(p,"removed"),pos(p));
 for(int t=1;t<=life+2;t++){p.tick();out.printf("T\t%d\t%d\t%d\t%b\t%s%n",t,i(p,"age"),i(p,"lifetime"),b(p,"removed"),pos(p));if(b(p,"removed"))break;}
 }}
 System.exit(0);}catch(Throwable e){e.printStackTrace();System.exit(1);}}
}
