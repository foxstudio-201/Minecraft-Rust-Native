import java.io.*;
import java.util.*;
import java.util.zip.ZipFile;
import com.google.gson.*;
import com.mojang.serialization.JsonOps;
import org.joml.Vector3fc;
import net.minecraft.SharedConstants;
import net.minecraft.server.Bootstrap;
import net.minecraft.core.*;
import net.minecraft.core.registries.*;
import net.minecraft.data.registries.VanillaRegistries;
import net.minecraft.world.attribute.*;
import net.minecraft.world.level.biome.*;
import net.minecraft.world.level.levelgen.*;
import net.minecraft.world.level.levelgen.densityfunction.*;
import net.minecraft.world.phys.Vec3;
public class BiomeVisualOracle{
 public static void main(String[]args)throws Exception{
  SharedConstants.tryDetectVersion();Bootstrap.bootStrap();
  var lookup=VanillaRegistries.createWorldLookup();var setting=lookup.lookupOrThrow(Registries.NOISE_SETTINGS).getOrThrow(NoiseGeneratorSettings.OVERWORLD);long seed=2641;
  var noise=RandomState.createForTesting(lookup.lookupOrThrow(Registries.NOISE),seed,setting.value());
  var bl=lookup.lookupOrThrow(Registries.BIOME);
  var list=new MultiNoiseBiomeSourceParameterList(MultiNoiseBiomeSourceParameterList.Preset.OVERWORLD,bl).parameters();
  var climate=noise.createClimateSampler(SamplerContext.builder().useBufferArena(new DensityBufferPool(10)).enableCaches().build());
  var zoom=new BiomeManager((x,y,z)->list.findValue(climate.sample(x,y,z)),BiomeManager.obfuscateSeed(seed));
  BiomeResolver resolver=(x,y,z)->zoom.getBiome(new BlockPos(x,y,z));
  try(ZipFile jar=new ZipFile(args[1]);PrintWriter out=new PrintWriter(args[0])){
    JsonObject attrs;try(var r=new InputStreamReader(jar.getInputStream(jar.getEntry("data/minecraft/dimension_type/overworld.json")))){attrs=JsonParser.parseReader(r).getAsJsonObject().getAsJsonObject("attributes");}
    var filtered=new JsonObject();
    for(String n:new String[]{"minecraft:visual/sky_color","minecraft:visual/fog_color"})if(attrs.has(n))filtered.add(n,attrs.get(n));
    var dim=EnvironmentAttributeMap.CODEC.parse(JsonOps.INSTANCE,filtered).getOrThrow();
    Vector3fc baseSky=dim.applyModifier(EnvironmentAttributes.SKY_COLOR,EnvironmentAttributes.SKY_COLOR.defaultValue());
    Vector3fc baseFog=dim.applyModifier(EnvironmentAttributes.FOG_COLOR,EnvironmentAttributes.FOG_COLOR.defaultValue());
    out.printf(Locale.ROOT,"D\t%s\t%s\t%s\t%s\t%s\t%s%n",baseSky.x(),baseSky.y(),baseSky.z(),baseFog.x(),baseFog.y(),baseFog.z());
    var ids=new IdentityHashMap<EnvironmentAttributeMap,Integer>();
    for(var h:bl.listElements().toList()){
       var b=h.value();var map=b.getAttributes();int id=ids.computeIfAbsent(map,k->ids.size());
       Vector3fc sky=map.applyModifier(EnvironmentAttributes.SKY_COLOR,baseSky),fog=map.applyModifier(EnvironmentAttributes.FOG_COLOR,baseFog);
       out.printf(Locale.ROOT,"B\t%s\t%d\t%s\t%s\t%s\t%s\t%s\t%s%n",h.key().identifier().getPath(),id,sky.x(),sky.y(),sky.z(),fog.x(),fog.y(),fog.z());
    }
    var cameras=new ArrayList<Vec3>();cameras.add(new Vec3(.5,69.62,.5));cameras.add(new Vec3(1417.5,105.62,2350.5));cameras.add(new Vec3(-2941.5,126.62,6940.5));cameras.add(new Vec3(126.5,-19.38,-174.5));
    for(int i=0;i<96;i++)cameras.add(new Vec3((i*98761)%20001-10000+.37,(i*23)%380-64+.62,(i*37919)%13001-6500+.81));
    int i=0;
    for(Vec3 cam:cameras){
       final int row=i++;
       out.printf(Locale.ROOT,"C\t%d\t%s\t%s\t%s%n",row,cam.x,cam.y,cam.z);
       GaussianSampler.sample(cam.scale(.25),(x,y,z,weight)->{
         int bx=x*4+2,by=y*4+2,bz=z*4+2;var h=resolver.getBiome(bx,by,bz);
         out.printf(Locale.ROOT,"S\t%d\t%d\t%d\t%d\t%s\t%s%n",row,bx,by,bz,h.unwrapKey().orElseThrow().identifier().getPath(),Double.toString(weight));
       });
       var interp=new SpatialAttributeInterpolator().sampleBiomes(resolver,cam);
       Vector3fc sky=interp.applyAttributeLayer(EnvironmentAttributes.SKY_COLOR,baseSky),fog=interp.applyAttributeLayer(EnvironmentAttributes.FOG_COLOR,baseFog);
       out.printf(Locale.ROOT,"E\t%d\t%s\t%s\t%s\t%s\t%s\t%s%n",row,sky.x(),sky.y(),sky.z(),fog.x(),fog.y(),fog.z());
    }
  }
 }
}
