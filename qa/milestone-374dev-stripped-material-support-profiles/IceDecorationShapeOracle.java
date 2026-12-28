import net.minecraft.SharedConstants;
import net.minecraft.server.Bootstrap;
import net.minecraft.core.*;
import net.minecraft.core.registries.BuiltInRegistries;
import net.minecraft.resources.Identifier;
import net.minecraft.world.level.*;
import net.minecraft.world.level.block.*;
import net.minecraft.world.level.block.state.BlockState;
import net.minecraft.world.phys.shapes.VoxelShape;
import java.nio.file.*;
import java.util.*;
import java.io.*;
import java.lang.reflect.*;
class IceDecorationShapeOracle{
 static String name(BlockState s){String n=BuiltInRegistries.BLOCK.getKey(s.getBlock()).toString();TreeMap<String,String> p=new TreeMap<>();s.getValues().forEach(v->p.put(v.property().getName(),v.valueName()));return p.isEmpty()?n:n+"["+String.join(",",p.entrySet().stream().map(v->v.getKey()+"="+v.getValue()).toList())+"]";}
 static String shape(VoxelShape s){return String.join(";",s.toAabbs().stream().map(b->String.format(java.util.Locale.ROOT,"%.9f,%.9f,%.9f,%.9f,%.9f,%.9f",b.minX,b.minY,b.minZ,b.maxX,b.maxY,b.maxZ)).toList());}
 public static void main(String[]args)throws Exception {
  SharedConstants.tryDetectVersion();Bootstrap.bootStrap();
  var acc=net.minecraft.world.level.storage.LevelStorageSource.createDefault(Path.of(args[1])).createAccess("ice-decor-shape-fixture");
  var srv=net.minecraft.gametest.framework.GameTestServer.create(Thread.currentThread(),acc,net.minecraft.server.packs.repository.ServerPacksSource.createPackRepository(acc),Optional.empty(),false,1);var init=net.minecraft.gametest.framework.GameTestServer.class.getDeclaredMethod("initServer");init.setAccessible(true);init.invoke(srv);
  var names=new TreeSet<String>();for(var n:RuntimeLightProfilesOracle.NAMES)names.add(n);names.add("snow");names.add("ice_crystal");
  var pos=BlockPos.ZERO;
  var snow=Blocks.SNOW.defaultBlockState();
  var crystal=Blocks.ICE_CRYSTAL.defaultBlockState().setValue(net.minecraft.world.level.block.state.properties.BlockStateProperties.FACING, Direction.UP);
  try(var out=new PrintWriter(args[0])){
   for(var n:names){
    for(var state:BuiltInRegistries.BLOCK.getValue(Identifier.withDefaultNamespace(n)).getStateDefinition().getPossibleStates()){
     LevelReader view=(LevelReader)Proxy.newProxyInstance(LevelReader.class.getClassLoader(),new Class[]{LevelReader.class},(o,m,a)->{
      if(m.getName().equals("getBlockState"))return ((BlockPos)a[0]).equals(pos.below())?state:Blocks.AIR.defaultBlockState();
      if(m.getName().equals("getFluidState"))return ((BlockPos)a[0]).equals(pos.below())?state.getFluidState():Blocks.AIR.defaultBlockState().getFluidState();
      if(m.getName().equals("getMinY"))return -64;
      if(m.getName().equals("getHeight"))return 384;
      if(m.isDefault())return InvocationHandler.invokeDefault(o,m,a);
      throw new UnsupportedOperationException(m.toString());
     });
     out.printf("%s\t%b\t%b\t%b\t%s\t%s\t%s\t%.8f%n",name(state),state.isSolid(),snow.canSurvive(view,pos),crystal.canSurvive(view,pos),shape(state.getShape(EmptyBlockGetter.INSTANCE,pos)),shape(state.getCollisionShape(EmptyBlockGetter.INSTANCE,pos)),shape(state.getOcclusionShape()),state.getDestroySpeed(EmptyBlockGetter.INSTANCE,pos));
    }
   }
  }
 System.exit(0);
 }
}











