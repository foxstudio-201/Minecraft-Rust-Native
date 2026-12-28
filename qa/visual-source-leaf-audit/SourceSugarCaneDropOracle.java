import net.minecraft.SharedConstants;import net.minecraft.server.Bootstrap;import net.minecraft.gametest.framework.GameTestServer;import net.minecraft.server.packs.repository.ServerPacksSource;import net.minecraft.world.level.storage.LevelStorageSource;import net.minecraft.server.level.*;import net.minecraft.world.level.block.*;import net.minecraft.world.level.block.state.properties.*;import net.minecraft.world.entity.item.ItemEntity;import net.minecraft.world.phys.AABB;import net.minecraft.core.*;import net.minecraft.world.ticks.*;import net.minecraft.world.level.chunk.storage.SerializableChunkData;import net.minecraft.world.level.chunk.PalettedContainerFactory;import java.nio.file.*;import java.io.*;import java.util.*;
public class SourceSugarCaneDropOracle{
public static void main(String[]a){try{
SharedConstants.tryDetectVersion();Bootstrap.bootStrap();var acc=LevelStorageSource.createDefault(Path.of(a[1])).createAccess("isolated-cane-drop");var srv=GameTestServer.create(Thread.currentThread(),acc,ServerPacksSource.createPackRepository(acc),Optional.empty(),false,1);var init=GameTestServer.class.getDeclaredMethod("initServer");init.setAccessible(true);init.invoke(srv);var w=srv.overworld();w.getChunk(0,0);w.getChunk(1,0);var p=new BlockPos(15,111,8);var water=p.below().east();var air=Blocks.AIR.defaultBlockState();var cane=Blocks.SUGAR_CANE.defaultBlockState();var box=new net.minecraft.world.level.levelgen.structure.BoundingBox(10,105,3,20,120,13);var area=new AABB(p).inflate(4);
var ticks=w.getBlockTicks();var tickCheck=LevelTicks.class.getDeclaredField("tickCheck");tickCheck.setAccessible(true);tickCheck.set(ticks,(java.util.function.LongPredicate)(chunk->true));var tm=ServerLevel.class.getDeclaredField("serverLevelData");tm.setAccessible(true);var time=(net.minecraft.world.level.storage.ServerLevelData)tm.get(w);var tickBlock=ServerLevel.class.getDeclaredMethod("tickBlock",BlockPos.class,Block.class);tickBlock.setAccessible(true);
try(var out=new PrintWriter(a[0])){for(int scene=0;scene<4;scene++){
 for(int dx=-3;dx<=3;dx++)for(int dz=-3;dz<=3;dz++)for(int dy=-2;dy<=4;dy++)w.setBlock(p.offset(dx,dy,dz),air,2|16|32);
 w.setBlock(p.below(2),Blocks.STONE.defaultBlockState(),2|16|32);w.setBlock(p.below(),Blocks.DIRT.defaultBlockState(),2|16|32);w.setBlock(water,Blocks.WATER.defaultBlockState(),2|16|32);for(int i=0;i<3;i++)w.setBlock(p.above(i),cane.setValue(BlockStateProperties.AGE_15,10+i),2|16|32);
 for(var e:w.getEntitiesOfClass(ItemEntity.class,area))e.discard();ticks.clearArea(box);w.getFluidTicks().clearArea(box);w.getRandom().setSeed(17);
 out.printf("C\t%d\t%d\t%d\t%d\t%d\t%d\t%d%n",scene,p.getX(),p.getY(),p.getZ(),water.getX(),water.getY(),water.getZ());
 w.setBlockAndUpdate(water,air);
 if(scene==1||scene==2||scene==3)w.setBlockAndUpdate(p.west(),Blocks.STONE.defaultBlockState());
 var c=w.getChunk(p);var packed=SerializableChunkData.copyOf(w,c).write();var parsed=SerializableChunkData.parse(w,PalettedContainerFactory.create(w.registryAccess()),packed);var pending=new LevelChunkTicks<Block>(parsed.packedTicks().blocks());pending.unpack(w.getGameTime());
 out.printf("N\t%d\t%d\t%b\t%b\t%d%n",scene,w.getGameTime(),ticks.hasScheduledTick(p,Blocks.SUGAR_CANE),pending.hasScheduledTick(p,Blocks.SUGAR_CANE),pending.count());for(var t:pending.getAll().filter(t->box.isInside(t.pos())).toList())out.printf("Q\t%d\t%s\t%d\t%d\t%d\t%d\t%s%n",scene,t.type(),t.pos().getX()-p.getX(),t.pos().getY()-p.getY(),t.pos().getZ()-p.getZ(),t.triggerTick()-w.getGameTime(),t.priority());
 if(scene==2)w.setBlockAndUpdate(water,Blocks.WATER.defaultBlockState());
 for(int i=0;i<=5;i++){if(scene==3&&i==2)w.setBlockAndUpdate(water,Blocks.WATER.defaultBlockState());
 int mask=0;for(int y=0;y<3;y++)if(ticks.hasScheduledTick(p.above(y),Blocks.SUGAR_CANE))mask|=1<<y;
 out.printf("T\t%d\t%d\t%d\t%b\t%d\t%d\t%d\t%d\t%d%n",scene,i,mask,w.getBlockState(p).is(Blocks.SUGAR_CANE)&&w.getBlockState(p).canSurvive(w,p),Block.getId(w.getBlockState(p)),Block.getId(w.getBlockState(p.above())),Block.getId(w.getBlockState(p.above(2))),w.getEntitiesOfClass(ItemEntity.class,area).stream().mapToInt(e->e.getItem().getCount()).sum(),Block.getId(w.getBlockState(water)));
 time.setGameTime(w.getGameTime()+1);ticks.tick(w.getGameTime(),1000,(pos,b)->{try{tickBlock.invoke(w,pos,b);}catch(Exception e){throw new RuntimeException(e);}});}
 var expected=new net.minecraft.world.level.levelgen.LegacyRandomSource(17);
var entities=w.getEntitiesOfClass(ItemEntity.class,area).stream().sorted(java.util.Comparator.comparingDouble(ItemEntity::getY)).toList();
int ordinal=0;
for(var e:entities){
var target=p.above(ordinal);double ex=target.getX()+.5+net.minecraft.util.Mth.nextDouble(expected,-.25,.25),ey=target.getY()+.5+net.minecraft.util.Mth.nextDouble(expected,-.25,.25)-net.minecraft.world.entity.EntityTypes.ITEM.getHeight()/2.0,ez=target.getZ()+.5+net.minecraft.util.Mth.nextDouble(expected,-.25,.25);
var vel=e.getDeltaMovement();var df=ItemEntity.class.getDeclaredField("pickupDelay");df.setAccessible(true);
if(Double.doubleToLongBits(ex)!=Double.doubleToLongBits(e.getX())||Double.doubleToLongBits(ey)!=Double.doubleToLongBits(e.getY())||Double.doubleToLongBits(ez)!=Double.doubleToLongBits(e.getZ()))throw new AssertionError("world position not exact");
out.printf(Locale.ROOT,"D\t%d\t%d\t%.17g\t%.17g\t%.17g\t%.17g\t%.17g\t%.17g\t%.9g\t%.9g\t%d\t%d\t%d%n",scene,ordinal,e.getX(),e.getY(),e.getZ(),vel.x,vel.y,vel.z,e.bobOffs,e.getYRot(),e.getAge(),df.getInt(e),e.getItem().getCount());ordinal++;
}
long aR=w.getRandom().nextLong(),eR=expected.nextLong();if(aR!=eR)throw new AssertionError("world RNG differs");out.printf("R\t%d\t%d\t%d%n",scene,aR,eR);
} }
System.exit(0);
}catch(Throwable e){e.printStackTrace();System.exit(1);}}
}