"""Lost responses must not replay gameplay input or leave old sockets open."""
import json
import socket
import threading
import unittest
from unittest.mock import patch
from debug_drive import DebugClient


class Stream:
    def __init__(self, events, name, reply=None, read_error=False, close_error=False):
        self.events, self.name, self.reply = events, name, reply
        self.read_error, self.close_error = read_error, close_error
    def write(self, line):self.events.append((self.name, 'write', json.loads(line)))
    def flush(self):pass
    def readline(self):
        if self.read_error:raise OSError('response lost after command execution')
        return json.dumps(self.reply)+'\n'
    def close(self):
        self.events.append((self.name, 'close'))
        if self.close_error:raise OSError('file close failed')


class Socket:
    def __init__(self, events, name, stream):self.events,self.name,self.stream=events,name,stream
    def close(self):self.events.append((self.name, 'close'))
    def settimeout(self, n):pass
    def setsockopt(self, *args):pass
    def makefile(self, mode):return self.stream


def client(events, **kw):
    d=DebugClient.__new__(DebugClient)
    d.f=Stream(events,'first-file',**kw);d.sock=Socket(events,'first-socket',d.f)
    return d


class Transport(unittest.TestCase):
    def test_lost_mutation_response_is_never_replayed(self):
        for command in ('input_frame','step_frames','press','press_sequence','wait_until','save'):
            with self.subTest(command=command):
                events=[];d=client(events,read_error=True)
                def reconnect():d.f=Stream(events,'second-file',{'ok':True})
                with patch.object(d,'_reconnect',side_effect=reconnect)as reconnect:
                    with self.assertRaisesRegex(OSError,'outcome.*unknown'):
                        d.cmd(cmd=command,count=3)
                self.assertEqual([e for e in events if e[1]=='write'],
                                 [('first-file','write',{'cmd':command,'count':3})])
                reconnect.assert_not_called()
                self.assertIn(('first-file','close'),events)
                self.assertIn(('first-socket','close'),events)

    def test_read_only_retry_closes_file_and_socket_before_connect(self):
        events=[];d=client(events,read_error=True)
        second=Socket(events,'second-socket',Stream(events,'second-file',{'ok':True,'data':7}))
        def connect(timeout):
            self.assertIn(('first-file','close'),events)
            self.assertIn(('first-socket','close'),events)
            events.append(('connect',timeout));d.sock=second
        with patch.object(d,'_connect',side_effect=connect):
            self.assertEqual(d.cmd(cmd='get_state'),{'ok':True,'data':7})
        self.assertEqual(len([e for e in events if e[1]=='write']),2)

    def test_second_read_failure_does_not_reconnect_again(self):
        events=[];d=client(events,read_error=True)
        with patch.object(d,'_reconnect')as reconnect:
            with self.assertRaises(OSError):d.cmd(cmd='get_state')
        reconnect.assert_called_once()

    def test_optional_ack_hint_failure_does_not_repeat_input(self):
        events=[];d=client(events,reply={'ok':True})
        with patch.object(socket,'TCP_QUICKACK',12,create=True), \
             patch.object(d.sock,'setsockopt',side_effect=OSError('unsupported')):
            self.assertEqual(d.cmd(cmd='input_frame',buttons=['a']),{'ok':True})
        self.assertEqual(len([e for e in events if e[1]=='write']),1)

    def test_real_socket_lost_response_preserves_exact_frame_count(self):
        listener=socket.socket()
        listener.bind(('127.0.0.1',0));listener.listen(2);listener.settimeout(3)
        port=listener.getsockname()[1];frames=[];errors=[]
        def serve():
            try:
                for _ in range(2):
                    conn,_=listener.accept()
                    with conn, conn.makefile('rb') as stream:
                        request=json.loads(stream.readline())
                        if request['cmd']=='step_frames':
                            frames.extend(range(request['count']))
                            # Execute the physical update request, then lose
                            # its response. An automatic retry doubles it.
                            if len(frames)==3:continue
                        conn.sendall((json.dumps({'ok':True,'data':{'frames':len(frames)}})+'\n').encode())
            except BaseException as e:errors.append(e)
            finally:listener.close()
        worker=threading.Thread(target=serve,daemon=True);worker.start()
        driver=DebugClient(port)
        try:
            with self.assertRaisesRegex(OSError,'outcome.*unknown'):
                driver.cmd(cmd='step_frames',count=3)
        finally:driver.close()
        observer=DebugClient(port)
        try:self.assertEqual(observer.cmd(cmd='get_state')['data']['frames'],3)
        finally:observer.close()
        worker.join(4);self.assertFalse(worker.is_alive());self.assertEqual(errors,[])

    def test_socket_closes_even_when_file_close_fails(self):
        events=[];d=client(events,close_error=True)
        d.close()
        self.assertIn(('first-socket','close'),events)


if __name__=='__main__':unittest.main()
