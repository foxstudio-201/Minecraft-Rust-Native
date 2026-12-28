import java.io.*;import java.lang.reflect.*;import java.util.*;
import net.minecraft.SharedConstants;import net.minecraft.server.Bootstrap;import net.minecraft.client.*;import net.minecraft.client.gui.*;import net.minecraft.client.gui.components.BossHealthOverlay;import net.minecraft.client.multiplayer.ClientLevel;import net.minecraft.client.renderer.fog.*;import net.minecraft.client.renderer.fog.environment.AtmosphericFogEnvironment;import net.minecraft.world.attribute.*;import net.minecraft.world.level.*;import net.minecraft.world.level.biome.*;import net.minecraft.world.level.dimension.BuiltinDimensionTypes;import net.minecraft.data.registries.VanillaRegistries;import net.minecraft.core.*;import net.minecraft.core.registries.Registries;import net.minecraft.world.Difficulty;import net.minecraft.world.phys.Vec3;import net.minecraft.world.level.material.FogType;import net.minecraft.world.level.lighting.*;import org.joml.Vector3f;import org.joml.Vector4f;
public class AtmosphericFogRangeOracle{
 static class FixtureLevel extends ClientLevel{
   Holder<Biome> current;LevelLightEngine light;
   FixtureLevel(){super(null,null,null,null,0,0,null,0);}
   @Override public Holder<Biome> getBiome(BlockPos p){return current;}
   @Override public LevelLightEngine getLightEngine(){return light;}
 }
 static class FixtureLight extends LevelLightEngine{
   LayerLightEventListener layer;
   FixtureLight(){super(null,false,false);}
   @Override public LayerLightEventListener getLayerListener(LightLayer l){return layer;}
 }
 static Field f(Class<?> c,String n)throws Exception{var x=c.getDeclaredField(n);x.setAccessible(true);return x;}
 @SuppressWarnings({"rawtypes","unchecked"}) static void attr(EnvironmentAttributeProbe p,EnvironmentAttribute a,Object v)throws Exception{p.getValue(a,1f);var m=(Map)f(EnvironmentAttributeProbe.class,"valueProbes").get(p);var x=m.get(a);f(x.getClass(),"lastValue").set(x,v);f(x.getClass(),"newValue").set(x,v);}
 public static void main(String[]args)throws Throwable{
  SharedConstants.tryDetectVersion();Bootstrap.bootStrap();var u=(sun.misc.Unsafe)f(sun.misc.Unsafe.class,"theUnsafe").get(null);
  // Isolated field transportation only; original FogRenderer.setupFog and
  // AtmosphericFogEnvironment.setupFog/updateRainFogState run unchanged.
  var client=(Minecraft)u.allocateInstance(Minecraft.class);f(Minecraft.class,"instance").set(null,client);var options=(Options)u.allocateInstance(Options.class);f(Minecraft.class,"options").set(client,options);var range=(OptionInstance<?>)u.allocateInstance(OptionInstance.class);f(Options.class,"cloudRange").set(options,range);
  var gui=(Gui)u.allocateInstance(Gui.class);var hud=(Hud)u.allocateInstance(Hud.class);var boss=(BossHealthOverlay)u.allocateInstance(BossHealthOverlay.class);f(Minecraft.class,"gui").set(client,gui);f(Gui.class,"hud").set(gui,hud);f(Hud.class,"bossOverlay").set(hud,boss);f(BossHealthOverlay.class,"events").set(boss,new LinkedHashMap<>());
  var level=(FixtureLevel)u.allocateInstance(FixtureLevel.class);var light=(FixtureLight)u.allocateInstance(FixtureLight.class);level.light=light;int[] sky={15};light.layer=(LayerLightEventListener)Proxy.newProxyInstance(LayerLightEventListener.class.getClassLoader(),new Class[]{LayerLightEventListener.class},(p,m,a)->{if(m.getName().equals("getLightValue"))return sky[0];throw new UnsupportedOperationException(m.toString());});
  var look=VanillaRegistries.createWorldLookup();f(Level.class,"dimensionTypeRegistration").set(level,look.lookupOrThrow(Registries.DIMENSION_TYPE).getOrThrow(BuiltinDimensionTypes.OVERWORLD));f(ClientLevel.class,"clientLevelData").set(level,new ClientLevel.ClientLevelData(Difficulty.NORMAL,false,false));var bl=look.lookupOrThrow(Registries.BIOME);
  var camera=new Camera();f(Camera.class,"fogType").set(camera,FogType.ATMOSPHERIC);f(Camera.class,"position").set(camera,new Vec3(0,64,0));((BlockPos.MutableBlockPos)f(Camera.class,"blockPosition").get(camera)).set(0,64,0);var probe=camera.attributeProbe();
  attr(probe,EnvironmentAttributes.FOG_COLOR,new Vector3f(.75f,.84f,1f));attr(probe,EnvironmentAttributes.SKY_COLOR,new Vector3f(.47f,.65f,1f));attr(probe,EnvironmentAttributes.SUNRISE_SUNSET_COLOR,new Vector4f(1f,.27f,.05f,.8f));attr(probe,EnvironmentAttributes.SUN_ANGLE,90f);
  var fog=(FogRenderer)u.allocateInstance(FogRenderer.class);var list=(List<?>)f(FogRenderer.class,"FOG_ENVIRONMENTS").get(null);var atmospheric=list.stream().filter(v->v instanceof AtmosphericFogEnvironment).findFirst().orElseThrow();var multiplier=f(AtmosphericFogEnvironment.class,"rainFogMultiplier");float[] timing={1f,1f};var delta=new DeltaTracker(){public float getGameTimeDeltaTicks(){return timing[0];}public float getGameTimeDeltaPartialTick(boolean b){return timing[1];}public float getRealtimeDeltaTicks(){return timing[0];}};
  try(var out=new PrintWriter(args[0])){int sequence=0;for(int rd:new int[]{2,3,4,8,16,32})for(int cr:new int[]{2,16,128})for(float start:new float[]{0f,10f})for(float end:new float[]{96f,1024f})for(boolean wet:new boolean[]{false,true}){
    f(OptionInstance.class,"value").set(range,cr);level.current=bl.getOrThrow(wet?Biomes.PLAINS:Biomes.BADLANDS);attr(probe,EnvironmentAttributes.FOG_START_DISTANCE,start);attr(probe,EnvironmentAttributes.FOG_END_DISTANCE,end);attr(probe,EnvironmentAttributes.SKY_FOG_END_DISTANCE,512f);attr(probe,EnvironmentAttributes.CLOUD_FOG_END_DISTANCE,2048f);multiplier.setFloat(atmospheric,0f);
    for(int t=0;t<40;t++){sky[0]=(t*7)%16;float rain=t<20?((t%11)/10f):1f-(t%11)/10f;level.setRainLevel(rain);level.setThunderLevel(0f);timing[0]=new float[]{.1f,.37f,1f,2f}[t%4];float old=multiplier.getFloat(atmospheric);FogData d=fog.setupFog(camera,rd,delta,0f,level,false);
     out.printf(Locale.ROOT,"%d\t%d\t%d\t%d\t%s\t%s\t%b\t%d\t%s\t%s\t%s\t%s\t%s\t%s\t%s\t%s\t%s\t%s%n",sequence,t,rd,cr,start,end,wet,sky[0],rain,timing[0],old,multiplier.getFloat(atmospheric),d.environmentalStart,d.environmentalEnd,d.renderDistanceStart,d.renderDistanceEnd,d.skyEnd,d.cloudEnd);
    }sequence++;
  }}
 }
}
