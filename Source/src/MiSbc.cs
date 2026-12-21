using System;
using System.IO;
using System.Runtime.InteropServices;

// Each hold owns a fresh synthesis filter state. Never share state between recordings.
internal sealed class MiSbc : IDisposable {
    [DllImport("MiSbc.dll",CallingConvention=CallingConvention.Cdecl)]
    [DefaultDllImportSearchPaths(DllImportSearchPath.AssemblyDirectory | DllImportSearchPath.System32)]
    static extern IntPtr mi_open();
    [DllImport("MiSbc.dll",CallingConvention=CallingConvention.Cdecl)]
    [DefaultDllImportSearchPaths(DllImportSearchPath.AssemblyDirectory | DllImportSearchPath.System32)]
    static extern int mi_frame(IntPtr context,[In]byte[] frame,int n,[Out]byte[] samples,int capacity);
    [DllImport("MiSbc.dll",CallingConvention=CallingConvention.Cdecl)]
    [DefaultDllImportSearchPaths(DllImportSearchPath.AssemblyDirectory | DllImportSearchPath.System32)]
    static extern void mi_close(IntPtr context);
    IntPtr context;
    readonly byte[] packet=new byte[57];
    internal readonly byte[] Pcm=new byte[240];
    internal MiSbc(){
        context=mi_open();
        if(context==IntPtr.Zero)throw new InvalidOperationException("Cannot initialize mSBC");
    }
    internal void ReadFrame(Stream input,int first){
        if(first!=173)throw new InvalidDataException();
        packet[0]=(byte)first;
        for(int pos=1;pos<packet.Length;){
            int n=input.Read(packet,pos,packet.Length-pos);
            if(n==0)throw new EndOfStreamException();
            pos+=n;
        }
        if(mi_frame(context,packet,packet.Length,Pcm,Pcm.Length)!=Pcm.Length)
            throw new InvalidDataException("Invalid mSBC frame");
    }
    public void Dispose(){
        if(context!=IntPtr.Zero){mi_close(context);context=IntPtr.Zero;}
    }
    internal static int Compare(){
        try{
            using(var decoder=new MiSbc())
            using(var input=Console.OpenStandardInput())
            using(var output=Console.OpenStandardOutput()){
                int first;
                while((first=input.ReadByte())>=0){
                    decoder.ReadFrame(input,first);
                    output.Write(decoder.Pcm,0,decoder.Pcm.Length);
                }
            }
            return 0;
        }catch(InvalidDataException){return 12;}catch(EndOfStreamException){return 12;}catch{return 11;}
    }
}