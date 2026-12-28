import java.io.*;import java.util.*;import net.minecraft.SharedConstants;import net.minecraft.server.Bootstrap;import net.minecraft.world.ticks.*;import net.minecraft.world.level.ChunkPos;import net.minecraft.world.level.material.*;import net.minecraft.core.*;import net.minecraft.core.registries.BuiltInRegistries;import net.minecraft.nbt.NbtOps;
public class SourceFluidParkedTicksOracle{
 static String f(Fluid f){return BuiltInRegistries.FLUID.getKey(f).toString();}
 static String p(BlockPos p){return p.getX()+"\t"+p.getY()+"\t"+p.getZ();}
 public static void main(String[]a)throws Exception{SharedConstants.tryDetectVersion();Bootstrap.bootStrap();var codec=SavedTick.codec(BuiltInRegistries.FLUID.byNameCodec()).listOf();try(var o=new PrintWriter(a[0])){int id=0;for(boolean reverse:new boolean[]{false,true})for(boolean addWhilePending:new boolean[]{false,true}){
 var ch=new ChunkPos(1,0);var x=new BlockPos(20,160,8);var y=new BlockPos(21,160,8);var c=new LevelChunkTicks<Fluid>();var l=new LevelTicks<Fluid>(k->true);l.addContainer(ch,c);
 Fluid[] fs={Fluids.WATER,Fluids.LAVA,Fluids.WATER};BlockPos[] ps={x,x,y};long[] due={98,105,102};int[] order=reverse?new int[]{1,0,2}:new int[]{0,1,2};long seq=0;for(int i:order){l.schedule(new ScheduledTick<>(fs[i],ps[i],due[i],TickPriority.NORMAL,seq));o.printf("I\t%d\t%s\t%s\t%d\t%d%n",id,f(fs[i]),p(ps[i]),due[i],seq++);}
 var packed=c.pack(102);l.removeContainer(ch);o.printf("R\t%d\t102\t%d\t%b\t%b%n",id,l.count(),l.hasScheduledTick(x,Fluids.WATER),l.hasScheduledTick(x,Fluids.LAVA));
 // Original source missing-container schedule, same identity then other fluid at separate position, nothing inserted.
 for(int n=0;n<3;n++){Fluid fl=n==0?Fluids.WATER:n==1?Fluids.LAVA:Fluids.LAVA;BlockPos q=n==2?y:x;l.schedule(new ScheduledTick<>(fl,q,130,TickPriority.EXTREMELY_HIGH,100+n));o.printf("M\t%d\t%d\t%s\t%s\t%d\t%b%n",id,n,f(fl),p(q),l.count(),l.hasScheduledTick(q,fl));}
 var pending=new LevelChunkTicks<Fluid>(codec.parse(NbtOps.INSTANCE,codec.encodeStart(NbtOps.INSTANCE,packed).getOrThrow()).getOrThrow());l.addContainer(ch,pending);
 if(addWhilePending){var z=new BlockPos(22,160,8);l.schedule(new ScheduledTick<>(Fluids.LAVA,z,123,TickPriority.HIGH,24));l.schedule(new ScheduledTick<>(Fluids.WATER,x,120,TickPriority.HIGH,25));}
 for(long at:new long[]{110,120,200}){int n=0;var pp=pending.pack(at);for(var t:pp)o.printf("P\t%d\t%d\t%d\t%s\t%s\t%d\t%s%n",id,at,n++,f(t.type()),p(t.pos()),t.delay(),t.priority());if(!pp.subList(0,packed.size()).equals(packed))throw new AssertionError("pending original delay mutated");o.printf("N\t%d\t%d\t%d\t%d%n",id,at,pending.count(),pp.size());}
 pending.unpack(120);for(var t:pending.getAll().sorted(ScheduledTick.DRAIN_ORDER).toList())o.printf("U\t%d\t%s\t%s\t%d\t%s\t%d%n",id,f(t.type()),p(t.pos()),t.triggerTick(),t.priority(),t.subTickOrder());
 final int caseId=id;for(long gt=120;gt<=124;gt++){final long at=gt;int[] n={0};l.tick(gt,65536,(q,fl)->o.printf("E\t%d\t%d\t%d\t%s\t%s%n",caseId,at,n[0]++,f(fl),p(q)));}if(l.count()!=0)throw new AssertionError("not drained");id++;
 }o.printf("END\t%d%n",id);}System.exit(0);}
}
