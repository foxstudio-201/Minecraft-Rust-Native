import net.minecraft.SharedConstants;import net.minecraft.server.Bootstrap;import net.minecraft.gametest.framework.GameTestServer;import net.minecraft.server.packs.repository.ServerPacksSource;import net.minecraft.world.level.storage.LevelStorageSource;import net.minecraft.world.level.block.*;import net.minecraft.world.item.*;import net.minecraft.core.*;import net.minecraft.world.level.levelgen.structure.BoundingBox;import net.minecraft.world.ticks.*;import net.minecraft.world.level.chunk.storage.SerializableChunkData;import net.minecraft.world.level.material.*;import java.nio.file.*;import java.util.*;import java.io.*;
public class SourceAzaleaEmptyQueueOracle{
public static void main(String[] a){try{
SharedConstants.tryDetectVersion();Bootstrap.bootStrap();var acc=LevelStorageSource.createDefault(Path.of(a[1])).createAccess("isolated-empty-queue");var srv=GameTestServer.create(Thread.currentThread(),acc,ServerPacksSource.createPackRepository(acc),Optional.empty(),false,1);var init=GameTestServer.class.getDeclaredMethod("initServer");init.setAccessible(true);init.invoke(srv);var w=srv.overworld();
var p=new BlockPos(15,111,8);var side=p.offset(1,4,0);var top=p.above();var area=new BoundingBox(8,110,1,22,131,15);
try(var out=new PrintWriter(a[0])){
out.printf("G\tinit\t%d\t%d%n",w.getGameTime(),srv.getTickCount());
for(int cx=0;cx<=1;cx++)w.getChunk(cx,0);
for(int dx=-7;dx<=7;dx++)for(int dz=-7;dz<=7;dz++)for(int dy=-1;dy<=20;dy++){var q=p.offset(dx,dy,dz);var t=SourceAzaleaMealRetryOracle.initial(q,p,false,2);if(!w.getBlockState(q).equals(t))w.setBlock(q,t,2|16|32);}
w.getBlockTicks().clearArea(area);w.getFluidTicks().clearArea(area);w.getRandom().setSeed(0);var stack=new ItemStack(Items.BONE_MEAL,64);
for(int c=1;c<=3;c++)out.printf("F\t%d\t%d\t%d\t%b\t%d\t%b\t%b%n",c,w.getGameTime(),srv.getTickCount(),BoneMealItem.growCrop(stack,w,p),stack.getCount(),w.getFluidTicks().hasScheduledTick(top,Fluids.WATER),w.getFluidTicks().hasScheduledTick(side,Fluids.WATER));
for(int cx=0;cx<=1;cx++){
var chunk=w.getChunk(cx,0);
var before=SerializableChunkData.copyOf(w,chunk);var nbt=before.write();var parsed=SerializableChunkData.parse(w,net.minecraft.world.level.chunk.PalettedContainerFactory.create(w.registryAccess()),nbt);
var packed=parsed.packedTicks();var fluid=new LevelChunkTicks<Fluid>(packed.fluids());var block=new LevelChunkTicks<Block>(packed.blocks());
int f0=fluid.count(),b0=block.count();fluid.unpack(w.getGameTime());block.unpack(w.getGameTime());var pos=cx==0?top:side;
out.printf("Q\t%d\t%b\t%d\t%d\t%d\t%d\t%b\t%s%n",cx,nbt.contains("fluid_ticks"),packed.fluids().size(),packed.blocks().size(),fluid.count(),block.count(),fluid.hasScheduledTick(pos,Fluids.WATER),w.getBlockState(pos));
if(f0!=fluid.count()||b0!=block.count())throw new AssertionError("queue changed");
}}
System.exit(0);
}catch(Throwable t){t.printStackTrace();System.exit(1);}}
}