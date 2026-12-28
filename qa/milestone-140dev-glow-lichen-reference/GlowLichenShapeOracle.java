import net.minecraft.SharedConstants;import net.minecraft.server.Bootstrap;import net.minecraft.server.level.*;import net.minecraft.core.*;import net.minecraft.world.level.*;import net.minecraft.world.level.block.*;import net.minecraft.world.level.block.state.BlockState;import net.minecraft.world.level.block.state.properties.BlockStateProperties;import net.minecraft.world.phys.shapes.VoxelShape;import java.nio.file.*;import java.lang.reflect.*;import java.util.*;import java.io.*;
public class GlowLichenShapeOracle{
 static String shape(VoxelShape s){return String.join(";",s.toAabbs().stream().map(b->String.format(Locale.ROOT,"%.9f,%.9f,%.9f,%.9f,%.9f,%.9f",b.minX,b.minY,b.minZ,b.maxX,b.maxY,b.maxZ)).toList());}
 static final Direction[] DIR={Direction.NORTH,Direction.EAST,Direction.SOUTH,Direction.WEST,Direction.UP,Direction.DOWN};
 static BlockState with(int mask,boolean wet){var s=Blocks.GLOW_LICHEN.defaultBlockState().setValue(BlockStateProperties.WATERLOGGED,wet);for(int i=0;i<6;i++)s=s.setValue(MultifaceBlock.getFaceProperty(DIR[i]),(mask&(1<<i))!=0);return s;}
 public static void main(String[]a)throws Exception{
 SharedConstants.tryDetectVersion();Bootstrap.bootStrap();var acc=net.minecraft.world.level.storage.LevelStorageSource.createDefault(Path.of(a[1])).createAccess("lichen-shapes");var srv=net.minecraft.gametest.framework.GameTestServer.create(Thread.currentThread(),acc,net.minecraft.server.packs.repository.ServerPacksSource.createPackRepository(acc),Optional.empty(),false,1);var init=net.minecraft.gametest.framework.GameTestServer.class.getDeclaredMethod("initServer");init.setAccessible(true);init.invoke(srv);var w=srv.overworld();w.getChunk(0,0);var p=new BlockPos(8,101,8);
 try(var out=new PrintWriter(a[0])){
 for(int mask=0;mask<64;mask++)for(boolean wet:new boolean[]{false,true}){
  var s=with(mask,wet);out.printf("S\t%d\t%b\t%d\t%s\t%d\t%d\t%s\t%s\t%s\t%.9g%n",mask,wet,Block.getId(s),RuntimeLightProfilesOracle.name(s),s.getLightEmission(),s.getLightDampening(),shape(s.getShape(EmptyBlockGetter.INSTANCE,p)),shape(s.getCollisionShape(EmptyBlockGetter.INSTANCE,p)),shape(s.getOcclusionShape()),s.getDestroySpeed(EmptyBlockGetter.INSTANCE,p));
  for(int support=0;support<64;support++){final int sup=support;var view=(LevelReader)Proxy.newProxyInstance(LevelReader.class.getClassLoader(),new Class[]{LevelReader.class},(o,m,args)->{
      if(m.getName().equals("getBlockState")||m.getName().equals("getFluidState")){var q=(BlockPos)args[0];BlockState b=Blocks.AIR.defaultBlockState();for(int i=0;i<6;i++)if(q.equals(p.relative(DIR[i]))&&(sup&(1<<i))!=0)b=Blocks.STONE.defaultBlockState();return m.getName().equals("getBlockState")?b:b.getFluidState();}
      if(m.getName().equals("getMinY"))return -64;if(m.getName().equals("getHeight"))return 384;if(m.isDefault())return InvocationHandler.invokeDefault(o,m,args);throw new UnsupportedOperationException(m.toString());});
     out.printf("C\t%d\t%b\t%d\t%b%n",mask,wet,support,s.canSurvive(view,p));}
  for(int f=0;f<6;f++){
    for(int i=0;i<6;i++)w.setBlock(p.relative(DIR[i]),Blocks.STONE.defaultBlockState(),2);
    w.setBlock(p,s,2);w.setBlock(p.relative(DIR[f]),Blocks.AIR.defaultBlockState(),3);
    out.printf("U\t%d\t%b\t%d\t%s%n",mask,wet,f,RuntimeLightProfilesOracle.name(w.getBlockState(p)));
    w.setBlock(p,Blocks.AIR.defaultBlockState(),2);
  }
 }
 }System.exit(0);}
}
