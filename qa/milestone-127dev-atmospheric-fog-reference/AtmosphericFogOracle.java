import java.io.*;import java.lang.reflect.*;import java.util.*;
import net.minecraft.SharedConstants;import net.minecraft.server.Bootstrap;
import net.minecraft.client.Camera;import net.minecraft.client.multiplayer.ClientLevel;
import net.minecraft.client.renderer.fog.FogRenderer;import net.minecraft.client.renderer.fog.environment.AtmosphericFogEnvironment;
import net.minecraft.world.attribute.*;import net.minecraft.world.level.Level;import net.minecraft.world.level.dimension.BuiltinDimensionTypes;import net.minecraft.data.registries.VanillaRegistries;import net.minecraft.core.registries.Registries;import net.minecraft.world.Difficulty;import net.minecraft.world.phys.Vec3;import net.minecraft.world.level.material.FogType;import org.joml.*;
public class AtmosphericFogOracle {
 static Field field(Class<?> c,String n)throws Exception{var f=c.getDeclaredField(n);f.setAccessible(true);return f;}
 @SuppressWarnings({"rawtypes","unchecked"}) static void attr(EnvironmentAttributeProbe p,EnvironmentAttribute a,Object v)throws Exception{p.getValue(a,1f);var m=(Map)field(EnvironmentAttributeProbe.class,"valueProbes").get(p);var x=m.get(a);field(x.getClass(),"lastValue").set(x,v);field(x.getClass(),"newValue").set(x,v);}
 public static void main(String[] args)throws Throwable{
  SharedConstants.tryDetectVersion();Bootstrap.bootStrap();var o=field(sun.misc.Unsafe.class,"theUnsafe");var u=(sun.misc.Unsafe)o.get(null);
  // Synthetic field-only objects inside this isolated JVM. No world/network or GPU
  // initialization; original getBaseColor and computeFogColor run unchanged.
  var level=(ClientLevel)u.allocateInstance(ClientLevel.class);var fog=(FogRenderer)u.allocateInstance(FogRenderer.class);var camera=new Camera();var probe=camera.attributeProbe();field(Camera.class,"fogType").set(camera,FogType.ATMOSPHERIC);
  var original=VanillaRegistries.createWorldLookup().lookupOrThrow(Registries.DIMENSION_TYPE).getOrThrow(BuiltinDimensionTypes.OVERWORLD);field(Level.class,"dimensionTypeRegistration").set(level,original);
  var color=FogRenderer.class.getDeclaredMethod("computeFogColor",Camera.class,float.class,ClientLevel.class,int.class,float.class,Vector4f.class);color.setAccessible(true);var originalBase=new AtmosphericFogEnvironment();
  try(var out=new PrintWriter(args[0])){
   float[] fogBase={.75f,.84f,1f};float[] skyBase={.47f,.65f,1f};float[] sunset={1f,.27f,.05f,.8f};
   float skyEnd=EnvironmentAttributes.SKY_FOG_END_DISTANCE.defaultValue();
   out.printf(Locale.ROOT,"D\t%s\t%s\t%s\t%s\t%s%n",EnvironmentAttributes.FOG_START_DISTANCE.defaultValue(),EnvironmentAttributes.FOG_END_DISTANCE.defaultValue(),skyEnd,EnvironmentAttributes.CLOUD_FOG_END_DISTANCE.defaultValue(),EnvironmentAttributes.WATER_FOG_END_DISTANCE.defaultValue());
   attr(probe,EnvironmentAttributes.FOG_COLOR,new Vector3f(fogBase));attr(probe,EnvironmentAttributes.SKY_COLOR,new Vector3f(skyBase));attr(probe,EnvironmentAttributes.SUNRISE_SUNSET_COLOR,new Vector4f(sunset));attr(probe,EnvironmentAttributes.SKY_FOG_END_DISTANCE,skyEnd);
   for(boolean flat:new boolean[]{false,true}){var data=new ClientLevel.ClientLevelData(Difficulty.NORMAL,false,flat);field(ClientLevel.class,"clientLevelData").set(level,data);
    for(int rd:new int[]{2,3,4,8,16,32})for(float angle:new float[]{0f,1f,90f,179.99f,180f,270f,359.99f,360f})for(float forward:new float[]{-1f,-.5f,0f,.5f,1f}){
     attr(probe,EnvironmentAttributes.SUN_ANGLE,angle);((Vector3f)field(Camera.class,"forwards").get(camera)).set(forward,0f,(float)java.lang.Math.sqrt(1f-forward*forward));
     for(float y:new float[]{-64f,-63.5f,-56f,-32f,64f})for(float rain:new float[]{0f,.3f,1f})for(float rawThunder:new float[]{0f,.7f,1f}){
      level.setRainLevel(rain);level.setThunderLevel(rawThunder);float thunder=level.getThunderLevel(1f);field(Camera.class,"position").set(camera,new Vec3(0,y,0));var a=originalBase.getBaseColor(level,camera,rd,1f);var c=new Vector4f();color.invoke(fog,camera,1f,level,rd,0f,c);
      out.printf(Locale.ROOT,"C\t%b\t%d\t%s\t%s\t%s\t%s\t%s\t%s\t%s\t%s\t%s\t%s\t%s\t%s%n",flat,rd,angle,forward,y,rain,thunder,a.x(),a.y(),a.z(),c.x,c.y,c.z,c.w);
     }
    }
   }
  }
 }
}

